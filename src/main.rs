use clap::Parser;
use std::path::PathBuf;
use hound::{WavReader, WavWriter};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input WAV file    
    input: PathBuf,

    /// Output WAV file    
    output: Option<PathBuf>,

    /// Amplification factor
    #[arg(short, long)]
    factor: Option<f64>,
}

fn main() {
    let args = Args::parse();

    let mut reader = WavReader::open(&args.input).expect("Failed to open WAV file");
    let spec = reader.spec();

    let factor = args.factor.unwrap_or(1.0);
    let output = args.output.unwrap_or_else(|| args.input.with_file_name(args.input.file_stem().unwrap().to_str().unwrap().to_string() + "_x" + &factor.to_string() + ".wav"));

    let mut writer = WavWriter::create(output, spec).expect("Failed to create WAV writer");
    
    let mut peak = 0.0;
    let mut sum_of_squares = 0.0;
    let mut count  = 0;
    let mut overflow_count = 0;

    for sample in reader.samples::<i16>() {

        if let Ok(sample) = sample {
            let amplified_sample = sample as f64 * factor;
            
            let abs_sample = amplified_sample.abs();
            if abs_sample > peak {
                peak = abs_sample;
            }

            sum_of_squares += amplified_sample * amplified_sample;

            let clamped = if amplified_sample > i16::MAX as f64 {
                overflow_count += 1;
                i16::MAX
            } else if amplified_sample < i16::MIN as f64 {
                overflow_count += 1;
                i16::MIN
            } else {
                amplified_sample as i16
            };

            writer.write_sample(clamped).unwrap();

            count += 1;
        }
    }

    let rms = (sum_of_squares as f64 / count as f64).sqrt();

    println!("Largest peak: {}, recommended factor = {}", peak, 32767.0 / peak);
    println!("RMS level: {}, recommended factor for 6 sigma = {}", rms, 32767.0 / rms / 6.0);
    println!("Overflow count: {} out of {} = {}%", overflow_count, count, (overflow_count as f64 / count as f64 * 100.0));
}
