use clap::Parser;
use game_engine::milestone1::obj_converter::obj_to_model_cpu;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    input_path: String,
    #[arg(short, long)]
    output_path: String,
}

fn main() {
    let Args {
        input_path,
        output_path,
    } = Args::parse();
    let model_cpu = obj_to_model_cpu(input_path);
    let bytes = postcard::to_allocvec(&model_cpu).unwrap();
    std::fs::write(&output_path, bytes).unwrap();    
}
