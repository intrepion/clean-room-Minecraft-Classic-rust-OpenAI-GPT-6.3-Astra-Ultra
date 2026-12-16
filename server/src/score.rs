use super::*;
use windkiln_engine::Game;

const CHALLENGE: &str = "mill-v1";
const FRAME: usize = 7;

pub(super) fn verify(replay: Replay) -> Outcome<u32> {
    let frames = replay.frames;
    if replay.challenge != CHALLENGE
        || frames.is_empty()
        || !frames.len().is_multiple_of(FRAME)
        || frames.len() > FRAME * 3600
    {
        return Err(Error::invalid_argument(
            "Expected a mill-v1 replay of 1 to 3600 ticks",
        ));
    }
    let mut game = Game::new(42);
    let ticks = frames.len() / FRAME;
    for (tick, f) in frames.as_chunks::<FRAME>().0.iter().enumerate() {
        let flags = f[6];
        let place = flags & 16 != 0;
        if flags > 31 || (place && tick + 1 != ticks) || f[0] == 128 || f[1] == 128 {
            return Err(Error::invalid_argument(
                "Only one final copper placement is permitted",
            ));
        }
        game.tick(play::decode(f, 0)?);
    }
    if game.lit_lamps() != 3 || game.last_edit().map(|edit| edit.cell) != Some([37, 25, 31]) {
        return Err(Error::failed_precondition("All three lamps must light"));
    }
    Ok(ticks as u32)
}

pub(super) fn record(tx: &Transaction<'_>, user: i64, ticks: u32) -> Outcome<Score> {
    let personal_best=tx.query_row(
        "INSERT INTO scores(user_id,challenge,ticks) VALUES(?,?,?)
         ON CONFLICT(user_id,challenge) DO UPDATE SET ticks=min(scores.ticks,excluded.ticks) RETURNING ticks",
        params![user,CHALLENGE,ticks],|r|r.get(0)).map_err(storage)?;
    let group_best = tx
        .query_row(
            "SELECT min(ticks) FROM scores WHERE challenge=?",
            [CHALLENGE],
            |r| r.get(0),
        )
        .map_err(storage)?;
    Ok(Score {
        elapsed_ticks: ticks,
        personal_best,
        group_best,
        ..Default::default()
    })
}
