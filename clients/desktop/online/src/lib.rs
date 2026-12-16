//! Optional native HTTP/2 transport for an explicitly joined garden.
mod proto {
    connectrpc::include_generated!();
}

use http::Uri;

/// A validated origin plus an existing shared world. Invitations are supplied
/// separately, so they never become part of a URL or CLI argument.
#[derive(Clone)]
pub struct Garden {
    origin: Uri,
    world: String,
}

impl Garden {
    pub fn new(origin: &str, world: &str) -> Result<Self, String> {
        let origin: Uri = origin.parse().map_err(|_| "Invalid garden URL")?;
        let loopback = matches!(origin.host(), Some("127.0.0.1" | "[::1]" | "localhost"));
        if !matches!(origin.scheme_str(), Some("https"))
            && !(loopback && origin.scheme_str() == Some("http"))
        {
            return Err("Use an HTTPS origin, or HTTP on loopback".into());
        }
        if origin.authority().is_none_or(|a| a.as_str().contains('@'))
            || origin.path() != "/"
            || origin.query().is_some()
        {
            return Err("Enter a server origin without credentials, a path or a query".into());
        }
        if world.is_empty()
            || world.len() > 80
            || !world
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err("Invalid world ID".into());
        }
        Ok(Self {
            origin,
            world: world.into(),
        })
    }
}

mod transport;
use proto::windkiln::v1 as api;
use std::collections::BTreeMap;
use transport::Stream;
use windkiln_engine::{Game, Input};
use windkiln_online::Link;

#[derive(Default)]
struct History {
    undo: Vec<([i32; 3], i64)>,
    redo: Vec<([i32; 3], i64)>,
    pending: Option<(i64, bool)>,
}

pub struct Session {
    stream: Stream,
    visitor: bool,
    revision: i64,
    me: i64,
    history: History,
    peers: BTreeMap<i64, [f32; 5]>,
    link: Link,
}

impl Garden {
    pub fn join(&self, invitation: String) -> Result<(Session, Game), String> {
        let (stream, visitor, initial) = self.open(invitation)?;
        if initial.kind != "join" || initial.world_id != self.world {
            return Err("Unexpected garden snapshot".into());
        }
        let mut world = Game::load(&initial.data).map_err(|e| e.to_string())?;
        let mut link = Link::default();
        link.connect(&mut world, visitor);
        Ok((
            Session {
                stream,
                visitor,
                link,
                history: History::default(),
                peers: BTreeMap::new(),
                revision: initial.revision,
                me: initial.device_id,
            },
            world,
        ))
    }
}

impl Session {
    pub fn revision(&self) -> i64 {
        self.revision
    }
    pub fn visitor(&self) -> bool {
        self.visitor
    }
}

impl Session {
    pub fn peers(&self) -> impl ExactSizeIterator<Item = [f32; 5]> + '_ {
        self.peers.values().copied()
    }

    /// Tick predicted motion. Edits become visible through poll after commit.
    pub fn tick(&mut self, world: &mut Game, mut input: Input) -> Result<(), String> {
        if input.pick || input.remove {
            input.place = false;
        }
        if input.pick {
            input.remove = false;
        }
        if input.select == 0 {
            input.select = world.player.selected;
        }
        self.link.step(world, input);
        for frame in self.link.inputs().as_chunks::<8>().0 {
            self.send(api::Command {
                frame: frame[..7].to_vec(),
                selected: frame[7].into(),
                ..Default::default()
            })?;
        }
        if (input.undo || input.redo) && self.history.pending.is_none() {
            let stack = if input.undo {
                &self.history.undo
            } else {
                &self.history.redo
            };
            if let Some(&(_, revision)) = stack.last() {
                self.send(api::Command {
                    undo_revision: revision,
                    ..Default::default()
                })?;
                self.history.pending = Some((revision, input.undo));
            }
        }
        Ok(())
    }

    fn send(&self, cmd: api::Command) -> Result<(), String> {
        self.stream
            .commands
            .try_send(cmd)
            .map_err(|_| "Garden stopped accepting input".into())
    }

    /// Drain committed changes without ever blocking a draw, including in menus.
    pub fn poll(&mut self, world: &mut Game) -> Result<(), String> {
        use std::sync::mpsc::TryRecvError;
        loop {
            let change = match self.stream.updates.try_recv() {
                Ok(update) => update?,
                Err(TryRecvError::Disconnected) => return Err("Lost garden connection".into()),
                Err(TryRecvError::Empty) => return Ok(()),
            };
            match change.kind.as_str() {
                "move" if change.device_id != self.me => {
                    let coords: [i32; 5] =
                        change.pose.try_into().map_err(|_| "Invalid player pose")?;
                    self.peers
                        .insert(change.device_id, coords.map(|n| n as f32 / 4096.));
                }
                "leave" => {
                    self.peers.remove(&change.device_id);
                }
                "edit" => {
                    let block = u8::try_from(change.block).map_err(|_| "Invalid block ID")?;
                    if self.revision.checked_add(1) != Some(change.revision)
                        || !world.set_block(change.x, change.y, change.z, block)
                    {
                        return Err("Shared world changed out of order. Rejoin the garden.".into());
                    }
                    self.revision = change.revision;
                    self.history.committed(&change, change.device_id == self.me);
                }
                _ => {}
            }
        }
    }
}

impl History {
    fn committed(&mut self, change: &api::Update, mine: bool) {
        // The host rejects an undo if any later edit touched that cell.
        let cell = [change.x, change.y, change.z];
        self.undo.retain(|(at, _)| *at != cell);
        self.redo.retain(|(at, _)| *at != cell);
        if !mine {
            return;
        }
        let record = (cell, change.revision);
        if change.undo_of == 0 {
            self.redo.clear();
            self.undo.push(record);
        } else if let Some((revision, undo)) = self.pending.take()
            && revision == change.undo_of
        {
            if undo {
                self.redo.push(record);
            } else {
                self.undo.push(record);
            }
        }
    }
}

impl Garden {
    /// No network flags leaves all argument processing to the offline client.
    pub fn from_args(args: &[impl AsRef<str>]) -> Result<Option<Self>, String> {
        if !args
            .iter()
            .any(|a| matches!(a.as_ref(), "--server" | "--world"))
        {
            return Ok(None);
        }
        let usage = "For shared play use --server ORIGIN --world ID without replay flags";
        let [a, b, c, d] = args else {
            return Err(usage.into());
        };
        match (a.as_ref(), c.as_ref()) {
            ("--server", "--world") => Self::new(b.as_ref(), d.as_ref()).map(Some),
            ("--world", "--server") => Self::new(d.as_ref(), b.as_ref()).map(Some),
            _ => Err(usage.into()),
        }
    }
}
