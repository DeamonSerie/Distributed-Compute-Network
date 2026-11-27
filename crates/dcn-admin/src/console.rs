//! Interactive console.

use std::io::BufRead;
use std::io::Write;

use crate::client::CoordinatorClient;
use crate::rendering::render_list_nodes;

pub fn run_console(mut client: CoordinatorClient) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Admin);
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let reader = stdin.lock();

    if client.is_connected() {
        let _ = writeln!(stdout, "DCN Admin Console (Connected)");
    } else {
        let _ = writeln!(stdout, "DCN Admin Console (Disconnected)");
    }
    let _ = writeln!(stdout, "Type 'help' for available commands");
    let _ = stdout.flush();

    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => break,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let cmd = parts.next().unwrap_or("");
        let args: Vec<&str> = parts.collect();
        logger.debug(format_args!("admin console command: {}", trimmed));

        match cmd {
            "help" => {
                let _ = writeln!(stdout, "Available commands:");
                let _ = writeln!(stdout, "  help                       - show this help");
                let _ = writeln!(stdout, "  list-nodes                 - list connected nodes");
                let _ = writeln!(stdout, "  status                     - network status");
                let _ = writeln!(stdout, "  metrics                    - aggregated metrics");
                let _ = writeln!(stdout, "  tasks                      - task counts");
                let _ = writeln!(stdout, "  set-limit <id> <pct>       - set contribution limit");
                let _ = writeln!(stdout, "  set-targets <id...>        - set compute targets");
                let _ = writeln!(stdout, "  node-metrics <id>          - metrics for one node");
                let _ = writeln!(stdout, "  cancel-task <id>           - cancel a task");
                let _ = writeln!(stdout, "  exit, quit                 - exit");
                let _ = stdout.flush();
            }
            "list-nodes" => match client.list_nodes() {
                Ok(response) => {
                    let _ = writeln!(stdout, "{}", render_list_nodes(response.as_str()));
                    let _ = stdout.flush();
                }
                Err(error) => {
                    let _ = writeln!(stdout, "Error: {}", error.message());
                    let _ = stdout.flush();
                }
            },
            "status" => match client.get_status() {
                Ok(response) => {
                    let _ = writeln!(stdout, "{}", response);
                    let _ = stdout.flush();
                }
                Err(error) => {
                    let _ = writeln!(stdout, "Error: {}", error.message());
                    let _ = stdout.flush();
                }
            },
            "metrics" => match client.get_metrics() {
                Ok(response) => {
                    let _ = writeln!(stdout, "{}", response);
                    let _ = stdout.flush();
                }
                Err(error) => {
                    let _ = writeln!(stdout, "Error: {}", error.message());
                    let _ = stdout.flush();
                }
            },
            "tasks" => match client.get_tasks() {
                Ok(response) => {
                    let _ = writeln!(stdout, "{}", response);
                    let _ = stdout.flush();
                }
                Err(error) => {
                    let _ = writeln!(stdout, "Error: {}", error.message());
                    let _ = stdout.flush();
                }
            },
            "set-limit" => {
                if args.len() >= 2 {
                    let percentage: f64 = args[1].parse().unwrap_or(0.0);
                    match client.set_node_limit(args[0], percentage) {
                        Ok(response) => {
                            let _ = writeln!(stdout, "{}", response);
                        }
                        Err(error) => {
                            let _ = writeln!(stdout, "Error: {}", error.message());
                        }
                    }
                } else {
                    let _ = writeln!(stdout, "set-limit requires node_id and percentage");
                }
                let _ = stdout.flush();
            }
            "set-targets" => {
                match client.set_compute_targets(&args) {
                    Ok(response) => {
                        let _ = writeln!(stdout, "{}", response);
                    }
                    Err(error) => {
                        let _ = writeln!(stdout, "Error: {}", error.message());
                    }
                }
                let _ = stdout.flush();
            }
            "node-metrics" => {
                if let Some(node_id) = args.first() {
                    match client.get_node_metrics(node_id) {
                        Ok(response) => {
                            let _ = writeln!(stdout, "{}", response);
                        }
                        Err(error) => {
                            let _ = writeln!(stdout, "Error: {}", error.message());
                        }
                    }
                } else {
                    let _ = writeln!(stdout, "node-metrics requires a node id");
                }
                let _ = stdout.flush();
            }
            "cancel-task" => {
                if let Some(task_id) = args.first() {
                    match client.cancel_task(task_id) {
                        Ok(response) => {
                            let _ = writeln!(stdout, "{}", response);
                        }
                        Err(error) => {
                            let _ = writeln!(stdout, "Error: {}", error.message());
                        }
                    }
                } else {
                    let _ = writeln!(stdout, "cancel-task requires a task id");
                }
                let _ = stdout.flush();
            }
            "exit" | "quit" => {
                break;
            }
            other => {
                let _ = writeln!(stdout, "Unknown command: {}", other);
                let _ = stdout.flush();
            }
        }
    }
}
