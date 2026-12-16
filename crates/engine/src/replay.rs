//! Headless reference replay for comparing native and WebAssembly simulation.
use windkiln_engine::{Game, replay_input};

fn main() -> Result<(), String> {
    let (mut seed, mut ticks) = (42, 600);
    let mut expected = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--help" {
            println!("windkiln-replay [--seed U32] [--ticks U64] [--expect HEX_DIGEST]");
            return Ok(());
        }
        let value = args
            .next()
            .ok_or_else(|| format!("Missing value for {flag}"))?;
        let invalid = || format!("Invalid value for {flag}");
        match flag.as_str() {
            "--seed" => seed = value.parse().map_err(|_| invalid())?,
            "--ticks" => ticks = value.parse().map_err(|_| invalid())?,
            "--expect" => expected = Some(u64::from_str_radix(&value, 16).map_err(|_| invalid())?),
            _ => return Err(format!("Unknown argument {flag}")),
        }
    }
    let mut game = Game::new(seed);
    for tick in 0..ticks {
        game.tick(replay_input(tick));
    }
    let digest = game.hash();
    println!("seed={seed} ticks={ticks} hash={digest:016x}");
    if let Some(other) = expected
        && other != digest
    {
        return Err(format!(
            "Replay mismatch. Expected {other:016x}, received {digest:016x}"
        ));
    }
    Ok(())
}
