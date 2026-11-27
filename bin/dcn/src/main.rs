//! DCN entry point.

use dcn_admin::run_console;
use dcn_config::CommandLine;
use dcn_config::ConfigLoader;
use dcn_coordinator::run_coordinator;
use dcn_worker::run_worker;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command_line = match CommandLine::parse(&args) {
        Ok(command_line) => command_line,
        Err(error) => {
            eprintln!("{}", error.message());
            eprintln!("{}", CommandLine::usage_text());
            std::process::exit(2);
        }
    };

    if command_line.show_help {
        print!("{}", CommandLine::usage_text());
        return;
    }
    if command_line.show_version {
        print!("{}", CommandLine::version_text());
        return;
    }

    let root = dcn_runtime::fs::FsRoot::current_working_directory();
    let config_path = command_line.config_path.resolve();
    let config = match ConfigLoader::load_or_default(&root, config_path.as_str()) {
        Ok(config) => {
            let mut config = config;
            config.role = command_line.role;
            config
        }
        Err(error) => {
            eprintln!("configuration error: {}", error.message());
            std::process::exit(2);
        }
    };

    match command_line.role {
        dcn_base::roles::ProcessRole::Coordinator => {
            println!("Starting DCN Coordinator...");
            if let Err(error) = run_coordinator(config) {
                eprintln!("coordinator error: {}", error.message());
                std::process::exit(1);
            }
        }
        dcn_base::roles::ProcessRole::Worker => {
            println!("Starting DCN Worker...");
            if let Err(error) = run_worker(config) {
                eprintln!("worker error: {}", error.message());
                std::process::exit(1);
            }
        }
        dcn_base::roles::ProcessRole::Admin => {
            println!("Starting DCN Admin CLI...");
            let host = config.coordinator_host.as_str().to_string();
            let port = config.coordinator_port.as_u16();
            match dcn_admin::client::connect_with_retry(host.as_str(), port, 3) {
                Ok(client) => run_console(client),
                Err(error) => {
                    eprintln!("Warning: Could not connect to coordinator: {}", error.message());
                    eprintln!("Commands will not execute. Start the coordinator first.");
                    // Run console with a disconnected client anyway.
                    run_console(dcn_admin::CoordinatorClient::new(host.as_str(), port));
                }
            }
        }
    }
}
