use antt_mm0::error::Result;

fn main() {
    if let Err(error) = run() {
        eprintln!("antt-mm0: {error}");
        std::process::exit(error.exit as i32);
    }
}

fn run() -> Result<()> {
    antt_mm0::cli::run(std::env::args().skip(1))
}
