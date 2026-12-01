fn main() {
    if std::env::args().any(|arg| arg == "--version") {
        println!("proof 0.0.1 {}", env!("SNAPSHOT"));
    } else {
        println!("Synthetic release rehearsal for workflow {}", env!("WORKFLOW"));
    }
}
