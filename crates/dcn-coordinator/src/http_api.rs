//! Minimal admin HTTP API on port 9001.

use std::io::Read;
use std::io::Write;
use std::net::TcpListener;
use std::net::TcpStream;

use crate::coordinator::Coordinator;

pub fn serve(coordinator: Coordinator, port: u16) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let listener = match TcpListener::bind(format!("0.0.0.0:{}", port)) {
        Ok(listener) => listener,
        Err(error) => {
            logger.warn(format_args!("admin HTTP API bind failed on {}: {}", port, error));
            return;
        }
    };
    logger.info(format_args!("admin HTTP API listening on {}", port));
    for incoming in listener.incoming() {
        if let Ok(mut stream) = incoming {
            let coordinator = coordinator.clone();
            std::thread::spawn(move || handle_http(&coordinator, &mut stream));
        }
    }
}

fn handle_http(coordinator: &Coordinator, stream: &mut TcpStream) {
    let mut buffer = [0u8; 4096];
    let size = stream.read(&mut buffer).unwrap_or(0);
    if size == 0 {
        return;
    }
    let request = String::from_utf8_lossy(&buffer[..size]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    let (status, body) = match path {
        "/status" => {
            let alive = coordinator.state.alive_node_count();
            let total = coordinator.state.node_count();
            let tasks = coordinator.state.task_count();
            (
                "200 OK",
                format!("{{\"nodes_total\":{},\"nodes_alive\":{},\"tasks\":{}}}", total, alive, tasks),
            )
        }
        "/nodes" => {
            let snapshot = coordinator.state.node_snapshot();
            let mut body = String::from("{\"nodes\":[");
            let mut first = true;
            for node in snapshot.nodes.iter() {
                if !first {
                    body.push(',');
                }
                first = false;
                body.push_str(&format!(
                    "{{\"id\":\"{}\",\"cpu_cores\":{},\"gpu_devices\":{},\"ram_gb\":{},\"alive\":{},\"cpu_util\":{},\"active_tasks\":{}}}",
                    node.node_id.as_text(),
                    node.resources.total_cpu_cores.as_u32(),
                    node.resources.total_gpu_devices.as_u32(),
                    node.resources.total_ram.as_gigabytes_f64(),
                    node.liveness.as_wire_integer(),
                    node.metrics.cpu_utilization.as_percent_f64(),
                    node.metrics.active_task_count.as_u32(),
                ));
            }
            body.push_str("]}");
            ("200 OK", body)
        }
        "/metrics" => {
            let snapshot = coordinator.state.node_snapshot();
            let tasks = coordinator.state.task_snapshot();
            let aggregate = dcn_metrics::MetricsAggregator::aggregate(&snapshot, &tasks, coordinator.now());
            (
                "200 OK",
                format!(
                    "{{\"node_id\":\"{}\",\"cpu_utilization\":{},\"gpu_utilization\":{},\"ram_usage_mb\":{},\"network_bandwidth_kbps\":{},\"task_queue_depth\":{},\"active_task_count\":{},\"timestamp\":{}}}",
                    aggregate.node_id.as_text(),
                    aggregate.cpu_utilization.as_percent_f64(),
                    aggregate.gpu_utilization.as_percent_f64(),
                    aggregate.ram_usage.as_megabytes_f64(),
                    aggregate.network_bandwidth.as_u64(),
                    aggregate.task_queue_depth.as_u32(),
                    aggregate.active_task_count.as_u32(),
                    aggregate.timestamp.as_i64(),
                ),
            )
        }
        _ => ("404 Not Found", String::from("{\"error\":\"not found\"}")),
    };

    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
        body
    );
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    if let Err(error) = stream.write_all(response.as_bytes()) {
        logger.warn(format_args!("could not write admin HTTP response: {}", error));
        return;
    }
    if let Err(error) = stream.flush() {
        logger.warn(format_args!("could not flush admin HTTP response: {}", error));
    }
}
