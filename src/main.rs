#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use cubesheet_scrambler::{Event, Scrambler, System};

    let (options, words): (Vec<_>, Vec<_>) = std::env::args().skip(1).partition(|a| a.starts_with("--"));
    let mut args = words.into_iter();
    let event = args.next().unwrap_or_else(|| "333".to_string());
    let count = args.next().map_or(Ok(1), |n| n.parse::<usize>());
    let (Ok(event), Ok(count)) = (event.parse::<Event>(), count) else {
        let ids: Vec<_> = Event::ALL.iter().map(|e| e.id()).collect();
        eprintln!("usage: cubesheet-scrambler [event] [count] [--lines] [--large]\nevents: {}", ids.join(" "));
        return std::process::ExitCode::FAILURE;
    };
    let has = |name: &str| options.iter().any(|o| o == name);
    let mut scrambler = if has("--large") { Scrambler::with_large_tables() } else { Scrambler::new() };
    for _ in 0..count {
        let text = scrambler.scramble(event, &mut System);
        println!("{}", if has("--lines") { text.replace('\n', "\\n") } else { text });
    }
    std::process::ExitCode::SUCCESS
}
