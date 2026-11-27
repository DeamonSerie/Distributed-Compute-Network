//! Rendering helpers for admin output.

use dcn_codec::json::JsonParser;

/// Renders the `list-nodes` response into the Zig-style table.
pub fn render_list_nodes(response: &str) -> String {
    let mut output = String::from("Connected Nodes:\n");
    output.push_str("═══════════════════════════════════════════════════════════════════\n");
    output.push_str("Node ID          │ CPU  │ GPU │ RAM(GB) │ Status   │ Util%\n");
    output.push_str("─────────────────┼──────┼─────┼─────────┼──────────┼───────\n");

    if let Ok(value) = JsonParser::parse(response) {
        if let Some(object) = value.as_object() {
            if let Some(nodes) = object.get("nodes").and_then(|v| v.as_array()) {
                for node in nodes.iter() {
                    if let Some(obj) = node.as_object() {
                        let id = obj.get("id").and_then(|v| v.as_text()).map(|t| t.as_text().into_owned()).unwrap_or_default();
                        let cpu = obj.get("cpu_cores").and_then(|v| v.as_integer()).unwrap_or(0);
                        let gpu = obj.get("gpu_devices").and_then(|v| v.as_integer()).unwrap_or(0);
                        let ram = obj.get("ram_gb").and_then(|v| v.as_float()).unwrap_or(0.0);
                        let alive = obj.get("alive").and_then(|v| v.as_integer()).unwrap_or(0);
                        let util = obj.get("cpu_util").and_then(|v| v.as_float()).unwrap_or(0.0);
                        let status = if alive == 1 { "ALIVE" } else { "DEAD " };
                        output.push_str(&format!(
                            "{:16} │ {:4} │ {:3} │ {:7.1} │ {:8} │ {:5.1}\n",
                            id, cpu, gpu, ram, status, util
                        ));
                    }
                }
            }
        }
    } else {
        output.push_str(response);
        output.push('\n');
    }
    output
}
