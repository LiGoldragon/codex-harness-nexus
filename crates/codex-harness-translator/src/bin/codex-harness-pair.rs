use translator_serving::{PairReading, PairRunning, Pairing};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    Pairing::launch(Pairing::from_arguments(std::env::args().skip(1).collect())?)?;
    Ok(())
}
