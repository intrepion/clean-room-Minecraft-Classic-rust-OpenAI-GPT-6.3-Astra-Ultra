use super::*;
use windkiln_engine::Game;

fn validate(id: &str, revision: i64) -> Outcome<()> {
    if id.is_empty()
        || id.len() > 80
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        || revision < 0
    {
        return Err(Error::invalid_argument("Invalid world ID or revision"));
    }
    Ok(())
}

pub(super) fn save(tx: &Transaction<'_>, me: Identity, req: SaveRequest) -> Outcome<Saved> {
    if me.role == "visitor" {
        return Err(forbidden());
    }
    validate(&req.world_id, req.base_revision)?;
    Game::load(&req.data).map_err(|e| Error::invalid_argument(e.to_string()))?;
    let current: i64 = tx
        .query_row(
            "SELECT IFNULL(MAX(revision),0) FROM versions WHERE world=?",
            [&req.world_id],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if req.base_revision > current {
        return Err(Error::failed_precondition("Unknown base revision"));
    }
    // Resolve conflicts in the same write transaction as the head read.
    let forked = current != req.base_revision;
    let (world_id, revision) = if forked {
        (format!("fork-{}", &fresh()?[..24]), 1)
    } else {
        (req.world_id.clone(), current + 1)
    };
    tx.execute("INSERT INTO versions(world,revision,author,data,forked_from,base_revision) VALUES(?,?,?,?,?,?)",
        params![world_id,revision,me.user,req.data,forked.then_some(req.world_id),req.base_revision]).map_err(storage)?;
    Ok(Saved {
        world_id,
        revision,
        forked,
        ..Default::default()
    })
}

pub(super) fn load(tx: &Transaction<'_>, world: &str, revision: i64) -> Outcome<Snapshot> {
    validate(world, revision)?;
    tx.query_row(
        "SELECT revision,data FROM versions WHERE world=?1 AND (?2=0 OR revision=?2) ORDER BY revision DESC LIMIT 1",
        params![world,revision], |r| Ok(Snapshot {world_id:world.into(),revision:r.get(0)?,data:r.get(1)?,..Default::default()}))
        .optional().map_err(storage)?.ok_or_else(||Error::not_found("World revision not found"))
}

// The server simulates movement separately for every player. Only the edit
// crosses into a world snapshot. A position is never written on movement.
pub(super) fn apply(
    tx: &Transaction<'_>,
    me: Identity,
    id: String,
    base: i64,
    edit: Option<windkiln_engine::Edit>,
    undo: i64,
) -> Outcome<Update> {
    use windkiln_engine::Edit;
    if me.role == "visitor" {
        return Err(forbidden());
    }
    let head = load(tx, &id, 0)?;
    if head.revision != base {
        return Err(stale());
    }
    let edit = match edit {
        Some(edit) => edit,
        None => tx
            .query_row(
                "SELECT e.x,e.y,e.z,e.after_id,e.before_id FROM edits e
             JOIN versions v USING(world,revision)
             WHERE e.world=?1 AND e.revision=?2 AND v.author=?3
             AND NOT EXISTS (
                 SELECT 1 FROM versions n LEFT JOIN edits next USING(world,revision)
                 WHERE n.world=e.world AND n.revision>e.revision
                   AND (next.revision IS NULL OR (e.x=next.x AND e.y=next.y AND e.z=next.z)))",
                params![id, undo, me.user],
                |r| {
                    Ok(Edit {
                        cell: [r.get(0)?, r.get(1)?, r.get(2)?],
                        before: r.get(3)?,
                        after: r.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(storage)?
            .ok_or_else(stale)?,
    };
    let [x, y, z] = edit.cell;
    let mut game = Game::load(&head.data).map_err(|_| Error::internal("Invalid snapshot"))?;
    if game.block(x, y, z) != edit.before || !game.set_block(x, y, z, edit.after) {
        return Err(stale());
    }
    let revision = base + 1;
    tx.execute(
        "INSERT INTO versions(world,revision,author,data,base_revision) VALUES(?,?,?,?,?)",
        params![id, revision, me.user, game.save(), base],
    )
    .map_err(storage)?;
    tx.execute(
        "INSERT INTO edits(world,revision,x,y,z,before_id,after_id) VALUES(?,?,?,?,?,?,?)",
        params![id, revision, x, y, z, edit.before, edit.after],
    )
    .map_err(storage)?;
    Ok(Update {
        world_id: id,
        revision,
        device_id: me.device,
        kind: "edit".into(),
        x,
        y,
        z,
        block: u32::from(edit.after),
        undo_of: undo,
        ..Default::default()
    })
}

pub(super) fn stale() -> Error {
    Error::aborted("World changed. Rejoin from your last confirmed revision.")
}
