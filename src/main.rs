#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use std::io::Write;
    use std::process::ExitCode;

    use cubesheet_scrambler::{Event, Scrambler, System};

    let (options, words): (Vec<_>, Vec<_>) = std::env::args().skip(1).partition(|a| a.starts_with("--"));
    let event = words.first().map_or(Ok(Event::Three), |id| id.parse());
    let count = words.get(1).map_or(Ok(1), |n| n.parse::<usize>());
    let known = options.iter().all(|o| ["--lines", "--large"].contains(&o.as_str()));
    let (Ok(event), Ok(count), true) = (event, count, known) else {
        let ids: Vec<_> = Event::ALL.iter().map(|e| e.id()).collect();
        eprintln!("usage: cubesheet-scrambler [event] [count] [--lines] [--large]\nevents: {}", ids.join(" "));
        return ExitCode::FAILURE;
    };
    let has = |name: &str| options.iter().any(|o| o == name);
    let mut scrambler = if has("--large") { Scrambler::with_large_tables() } else { Scrambler::new() };
    let mut out = std::io::stdout();
    for _ in 0..count {
        let text = scrambler.scramble(event, &mut System);
        let line = if has("--lines") { text.replace('\n', "\\n") } else { text };
        if writeln!(out, "{line}").is_err() {
            break;
        }
    }
    ExitCode::SUCCESS
}
