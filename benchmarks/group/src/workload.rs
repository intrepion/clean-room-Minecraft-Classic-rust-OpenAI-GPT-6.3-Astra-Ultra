use crate::{Result, host::Host};
use connectrpc::client::{BidiSendHalf, ClientConfig, HttpClient};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use windkiln_engine::{AIR, Game, STONE};
use windkiln_server::api::*;

const WORLD: &str = "group";
const PLAYERS: usize = 16;
const WARMUP: usize = 2 * PLAYERS;
type Event = (usize, Instant, Update);

fn client(url: &str, token: &str) -> Result<GardenClient<HttpClient>> {
    let config = ClientConfig::new(url.parse()?)
        .with_default_header("authorization", format!("Bearer {token}"));
    Ok(GardenClient::new(
        HttpClient::plaintext_http2_only(),
        config,
    ))
}

async fn claim(url: &str, invitation: String) -> Result<(GardenClient<HttpClient>, i64)> {
    let session = client(url, "")?
        .claim(ClaimRequest {
            label: "group benchmark".into(),
            invitation,
            ..Default::default()
        })
        .await?
        .into_owned();
    Ok((client(url, &session.token)?, session.device_id))
}

struct Player {
    commands: BidiSendHalf<Command>,
    device: i64,
}

struct Group {
    players: Vec<Player>,
    events: mpsc::Receiver<Event>,
    owner: GardenClient<HttpClient>,
    digest: u64,
}

impl Group {
    async fn join(host: &Host) -> Result<Self> {
        let (owner, owner_id) = claim(&host.url, host.invitation.clone()).await?;
        // One repeatable construction site in an otherwise fresh garden.
        let mut scene = Game::new(42);
        scene.set_block(32, 29, 50, STONE);
        scene.set_block(32, 29, 51, STONE);
        let data = scene.save();
        let digest = scene.hash();
        let saved = owner
            .save(SaveRequest {
                world_id: WORLD.into(),
                data: data.clone(),
                ..Default::default()
            })
            .await?;
        if saved.view().revision != 1 {
            return Err("world is not fresh".into());
        }
        let (tx, events) = mpsc::channel(PLAYERS * 2);
        let mut players = Vec::new();
        for index in 0..PLAYERS {
            let (mut stream, device) = if index == 0 {
                (owner.play().await?, owner_id)
            } else {
                let invitation = owner
                    .invite(InviteRequest {
                        role: "builder".into(),
                        ..Default::default()
                    })
                    .await?
                    .into_owned()
                    .invitation;
                let (peer, id) = claim(&host.url, invitation).await?;
                (peer.play().await?, id)
            };
            stream
                .send(Command {
                    world_id: WORLD.into(),
                    ..Default::default()
                })
                .await?;
            let joined = stream
                .message::<Update>()
                .await?
                .ok_or("missing join")?
                .to_owned_message();
            if joined.device_id != device
                || joined.kind != "join"
                || joined.revision != 1
                || joined.data != data
            {
                return Err("inconsistent join snapshot".into());
            }
            let (mut commands, mut incoming) = stream.into_split();
            let tx = tx.clone();
            tokio::spawn(async move {
                // Timestamp inside the stream's own reader so subscriber
                // order in the coordinator cannot determine the tail.
                while let Ok(Some(item)) = incoming.message::<Update>().await {
                    let stamp = Instant::now();
                    if item.kind() == "move" {
                        continue;
                    }
                    if tx
                        .send((index, stamp, item.to_owned_message()))
                        .await
                        .is_err()
                    {
                        return;
                    }
                }
                let _ = tx.send((index, Instant::now(), Update::default())).await;
            });
            // Level the camera from its initial -778/4096 radian pitch.
            commands.send(frame(0, 778)).await?;
            players.push(Player { commands, device });
        }
        Ok(Self {
            players,
            events,
            owner,
            digest,
        })
    }

    async fn edit(&mut self, step: usize) -> Result<(Duration, Duration)> {
        // Shift every pass so each participant removes and places once
        // in each block of 32 edits.
        let author = (step + step / PLAYERS) % PLAYERS;
        let revision = step as i64 + 2;
        let (flag, block) = if step.is_multiple_of(2) {
            (32, AIR)
        } else {
            (16, STONE)
        };
        let command = frame(flag, 0);
        let start = Instant::now();
        self.players[author].commands.send(command).await?;
        for (index, peer) in self.players.iter_mut().enumerate() {
            if index != author {
                peer.commands.send(frame(0, 0)).await?;
            }
        }
        let mut seen = [false; PLAYERS];
        let mut ack = Duration::ZERO;
        let mut publish = Duration::ZERO;
        for _ in 0..PLAYERS {
            let (peer, stamp, edit) = self.events.recv().await.ok_or("all readers closed")?;
            if seen[peer]
                || edit.kind != "edit"
                || edit.world_id != WORLD
                || edit.device_id != self.players[author].device
                || edit.revision != revision
                || (edit.x, edit.y, edit.z, edit.block) != (32, 29, 51, u32::from(block))
            {
                return Err(format!("peer {peer} failed validation at revision {revision}").into());
            }
            seen[peer] = true;
            let elapsed = stamp.duration_since(start);
            if peer == author {
                ack = elapsed;
            } else {
                publish = publish.max(elapsed);
            }
        }
        Ok((ack, publish))
    }
}

fn frame(flags: u8, pitch: i16) -> Command {
    let [lo, hi] = pitch.to_le_bytes();
    Command {
        frame: vec![0, 0, 0, 0, lo, hi, flags],
        selected: STONE.into(),
        ..Default::default()
    }
}

fn percentiles(mut values: Vec<Duration>) -> Value {
    values.sort_unstable();
    let us = |p: usize| values[(values.len() * p).div_ceil(100) - 1].as_secs_f64() * 1e6;
    json!({"p50":us(50).round() as u64,"p95":us(95).round() as u64,"p99":us(99).round() as u64})
}

pub async fn run(host: &Host, samples: usize) -> Result<Value> {
    let mut group = tokio::time::timeout(Duration::from_secs(30), Group::join(host)).await??;
    let deadline = Duration::from_secs(5);
    for step in 0..WARMUP {
        tokio::time::timeout(deadline, group.edit(step)).await??;
    }
    let mut ack = Vec::with_capacity(samples);
    let mut publish = Vec::with_capacity(samples);
    let before = host.cpu_seconds();
    let start = Instant::now();
    for step in WARMUP..WARMUP + samples {
        let (own, last_peer) = tokio::time::timeout(deadline, group.edit(step)).await??;
        ack.push(own);
        publish.push(last_peer);
    }
    let seconds = start.elapsed().as_secs_f64();
    let cpu = host
        .cpu_seconds()
        .zip(before)
        .map(|(end, begin)| end - begin);
    let load = group.owner.load(LoadRequest {
        world_id: WORLD.into(),
        ..Default::default()
    });
    let head = tokio::time::timeout(deadline, load).await??.into_owned();
    let digest = Game::load(&head.data).map_err(|e| e.to_string())?.hash();
    if head.revision != (1 + WARMUP + samples) as i64 || digest != group.digest {
        return Err("wrong final revision or save digest".into());
    }
    Ok(json!({
        "workload":"garden-group-v1","transport":"connect-h2-loopback",
        "seed":42,"players":PLAYERS,
        "samples":samples,"warmup":WARMUP,"revision":head.revision,
        "verified_deliveries":(samples + WARMUP)*PLAYERS,
        "initial_digest":format!("{:016x}",group.digest),"digest":format!("{digest:016x}"),
        "ack_us":percentiles(ack),"publish_us":percentiles(publish),
        "wall_seconds":seconds,"edits_per_second":samples as f64 / seconds,
        "server_cpu_seconds":cpu,"server_cpu_percent_one_core":cpu.map(|t|100.0*t/seconds),
        "os":std::env::consts::OS, "arch":std::env::consts::ARCH
    }))
}
