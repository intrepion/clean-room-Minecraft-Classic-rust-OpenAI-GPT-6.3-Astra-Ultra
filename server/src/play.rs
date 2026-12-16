use super::*;
use connectrpc::{InboundStream, ServiceStream};
use tokio::sync::{broadcast, mpsc};
use tokio::time::{Duration, timeout};
use tokio_stream::{StreamExt, wrappers::ReceiverStream};
use windkiln_engine::{BLOSSOM, Game, Input, TICK_RATE};

type Output = mpsc::Sender<Outcome<Update>>;

impl Server {
    pub(super) async fn open_stream(
        &self,
        key: Key,
        requests: InboundStream<Command>,
    ) -> ServiceResult<ServiceStream<Update>> {
        let me = self.transaction(move |tx| identity(tx, key)).await?;
        let permit = self
            .capacity
            .clone()
            .try_acquire_owned()
            .map_err(|_| Error::resource_exhausted("All 16 play slots are in use"))?;
        let server = self.clone();
        let (out, rx) = mpsc::channel(32);
        tokio::spawn(async move {
            let _permit = permit;
            if let Err(e) = server.session(key, me, requests, &out).await {
                let _ = out.send(Err(e)).await;
            }
        });
        Response::stream_ok(ReceiverStream::new(rx))
    }

    async fn session(
        &self,
        key: Key,
        me: Identity,
        mut requests: InboundStream<Command>,
        out: &Output,
    ) -> Outcome<()> {
        let join = timeout(Duration::from_secs(15), requests.next())
            .await
            .map_err(|_| Error::deadline_exceeded("Join timed out"))?
            .ok_or_else(|| Error::invalid_argument("Send a world ID"))??
            .to_owned_message();
        if join.revision < 0 || !join.frame.is_empty() || join.undo_revision != 0 {
            return Err(Error::invalid_argument("Join before sending input"));
        }
        let mut events = self.events.subscribe();
        let id = join.world_id;
        let initial = self
            .transaction(move |tx| {
                identity(tx, key)?;
                let snap = world::load(tx, &id, 0)?;
                let mut scene =
                    Game::load(&snap.data).map_err(|_| Error::internal("Invalid snapshot"))?;
                scene.tick(Input {
                    respawn: true,
                    ..Default::default()
                });
                Ok((snap, scene))
            })
            .await?;
        let (snapshot, scene) = initial;
        let mut player = Player {
            key,
            me,
            scene,
            world: snapshot.world_id,
            revision: snapshot.revision,
        };
        let mut first = player.update("join");
        if join.revision != player.revision {
            first.data = snapshot.data;
        }
        let roster = {
            let mut members = self
                .active
                .lock()
                .map_err(|_| Error::unavailable("Presence unavailable"))?;
            if members.contains_key(&player.me.device) {
                return Err(Error::already_exists("Device already playing"));
            }
            let others: Vec<_> = members
                .values()
                .filter(|peer| peer.world_id == player.world)
                .cloned()
                .collect();
            members.insert(player.me.device, player.update("move"));
            others
        };
        for update in std::iter::once(first).chain(roster) {
            if out.send(Ok(update)).await.is_err() {
                if let Ok(mut members) = self.active.lock() {
                    members.remove(&player.me.device);
                }
                return Ok(());
            }
        }
        let _ = self.events.send(player.update("move"));
        let result = player.run(self, &mut requests, &mut events, out).await;
        if let Ok(mut members) = self.active.lock() {
            members.remove(&player.me.device);
        }
        let _ = self.events.send(player.update("leave"));
        result
    }
}

struct Player {
    key: Key,
    me: Identity,
    scene: Game,
    world: String,
    revision: i64,
}

impl Player {
    fn update(&self, kind: &str) -> Update {
        let p = self.scene.player;
        let pose = p
            .position
            .into_iter()
            .chain([p.yaw, p.pitch])
            .map(|n| (n * 4096.0) as i32)
            .collect();
        Update {
            world_id: self.world.clone(),
            device_id: self.me.device,
            revision: self.revision,
            kind: kind.into(),
            pose,
            ..Default::default()
        }
    }

    async fn run(
        &mut self,
        host: &Server,
        requests: &mut InboundStream<Command>,
        events: &mut broadcast::Receiver<Update>,
        out: &Output,
    ) -> Outcome<()> {
        let mut check = tokio::time::interval(Duration::from_secs(30));
        let mut pace =
            tokio::time::interval(Duration::from_nanos(1_000_000_000 / u64::from(TICK_RATE)));
        pace.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let key = self.key;
        loop {
            tokio::select! {
                biased;
                _=out.closed()=>return Ok(()),
                result=events.recv()=>{
                    let change=result.map_err(|_|world::stale())?;
                    if change.kind=="revoked" && change.device_id==self.me.device {return Err(denied());}
                    if change.world_id!=self.world { continue; }
                    match change.kind.as_str() {
                        "reset" if change.revision>self.revision=>return Err(world::stale()),
                        "reset"=>continue,
                        "edit" if change.revision<=self.revision=>continue,
                        "edit"=>{
                            if change.revision!=self.revision+1 {return Err(world::stale());}
                            self.scene.set_block(change.x,change.y,change.z,change.block as u8);
                            self.revision=change.revision;
                        }
                        _ if change.device_id==self.me.device=>continue,
                        _=>{}
                    }
                    if out.send(Ok(change)).await.is_err() {return Ok(());}
                }
                _=check.tick()=>{host.transaction(move |tx|identity(tx,key)).await?;}
                request=requests.next()=>{
                    let Some(message)=request else { return Ok(()); };
                    pace.tick().await;
                    self.command(host,message?.to_owned_message()).await?;
                }
            }
        }
    }

    async fn command(&mut self, host: &Server, cmd: Command) -> Outcome<()> {
        if !cmd.world_id.is_empty()
            || cmd.revision != 0
            || cmd.selected > u32::from(BLOSSOM)
            || cmd.undo_revision < 0
        {
            return Err(Error::invalid_argument("Unexpected command fields"));
        }
        let edit = if cmd.undo_revision > 0 {
            if !cmd.frame.is_empty() {
                return Err(Error::invalid_argument("Undo is a separate command"));
            }
            None
        } else {
            let input = decode(&cmd.frame, cmd.selected as u8)?;
            if self.me.role == "visitor" && (input.place || input.remove) {
                return Err(forbidden());
            }
            self.scene.tick(input);
            let Some(edit) = self.scene.last_edit() else {
                if self.scene.ticks.is_multiple_of(3) {
                    let update = self.update("move");
                    if let Ok(mut members) = host.active.lock() {
                        members.insert(self.me.device, update.clone());
                    }
                    let _ = host.events.send(update);
                }
                return Ok(());
            };
            Some(edit)
        };
        let key = self.key;
        let world = self.world.clone();
        let base = self.revision;
        host.commit(move |tx| {
            let change =
                world::apply(tx, identity(tx, key)?, world, base, edit, cmd.undo_revision)?;
            Ok(((), Some(change)))
        })
        .await
    }
}

pub(super) fn decode(frame: &[u8], select: u8) -> Outcome<Input> {
    let &[forward, right, y0, y1, p0, p1, flags] = frame else {
        return Err(Error::invalid_argument("Expected a seven-byte frame"));
    };
    if flags > 127 || flags & 48 == 48 || forward == 128 || right == 128 {
        return Err(Error::invalid_argument("Invalid input flags or direction"));
    }
    Ok(Input {
        forward: f32::from(forward as i8) / 127.0,
        right: f32::from(right as i8) / 127.0,
        yaw: f32::from(i16::from_le_bytes([y0, y1])) / 4096.0,
        pitch: f32::from(i16::from_le_bytes([p0, p1])) / 4096.0,
        jump: flags & 1 != 0,
        descend: flags & 2 != 0,
        sprint: flags & 4 != 0,
        fly: flags & 8 != 0,
        place: flags & 16 != 0,
        remove: flags & 32 != 0,
        respawn: flags & 64 != 0,
        select,
        ..Default::default()
    })
}
