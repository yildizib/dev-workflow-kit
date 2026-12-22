use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    devflow::cli::start(&args, &mut std::io::stdout(), &mut std::io::stderr()).into()
}
