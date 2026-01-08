//! CLI for querying Home Assistant.

use clap::{Parser, Subcommand};
use ha_client::{HomeAssistantClient, OmadaClient};

#[derive(Parser)]
#[command(name = "ha-client")]
#[command(about = "Query Home Assistant entities and Omada Controller")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all entities
    States,
    /// List entities by domain
    Domain {
        /// Entity domain (e.g., device_tracker, switch, sensor)
        name: String,
    },
    /// Show full details for an entity
    Get {
        /// Entity ID (e.g., switch.poe_switch_port_1_poe)
        entity_id: String,
    },
    /// Search entities by pattern
    Search {
        /// Pattern to search for (case-insensitive)
        pattern: String,
    },
    /// Generate Omada hardware inventory report (via HA)
    Report {
        /// Output format: markdown, json
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// Query Omada Controller directly
    #[command(subcommand)]
    Omada(OmadaCommands),
}

#[derive(Subcommand)]
enum OmadaCommands {
    /// List devices from Omada Controller
    Devices {
        /// Output format: markdown, json
        #[arg(long, default_value = "markdown")]
        format: String,
    },
    /// List connected clients (devices connected to the network)
    Clients {
        /// Output format: markdown, json
        #[arg(long, default_value = "markdown")]
        format: String,
        /// Filter: show only wireless clients
        #[arg(long)]
        wireless: bool,
        /// Filter: show only wired clients
        #[arg(long)]
        wired: bool,
    },
    /// Show recent alerts from the controller
    Alerts {
        /// Output format: markdown, json
        #[arg(long, default_value = "markdown")]
        format: String,
        /// Number of days to look back (default: 7)
        #[arg(long, default_value = "7")]
        days: u32,
        /// Show only unresolved alerts
        #[arg(long)]
        active: bool,
    },
    /// Generate a consolidated network status report
    Report {
        /// Output format: markdown, json
        #[arg(long, default_value = "markdown")]
        format: String,
        /// Number of days to look back for alerts (default: 7)
        #[arg(long, default_value = "7")]
        days: u32,
    },
    /// List sites on the controller
    Sites,
    /// Debug: show raw sites API response
    DebugSites,
    /// Debug: show raw devices API response
    DebugDevices,
    /// Debug: show raw clients API response
    DebugClients,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let cli = Cli::parse();

    // Handle Omada commands separately (don't require HA credentials)
    if let Commands::Omada(omada_cmd) = cli.command {
        let omada = OmadaClient::from_env()?;
        return handle_omada_command(omada, omada_cmd).await;
    }

    let url = std::env::var("HA_URL").expect("HA_URL must be set");
    let token = std::env::var("HA_TOKEN").expect("HA_TOKEN must be set");

    let client = HomeAssistantClient::new(url, token);

    match cli.command {
        Commands::States => {
            let states = client.get_states().await?;
            println!("Found {} entities", states.len());
            for state in states.iter().take(20) {
                println!("  {} = {}", state.entity_id, state.state);
            }
            if states.len() > 20 {
                println!("  ... and {} more", states.len() - 20);
            }
        }
        Commands::Domain { name } => {
            let entities = client.get_entities_by_domain(&name).await?;
            println!("Found {} {} entities", entities.len(), name);
            for entity in &entities {
                println!("  {} = {}", entity.entity_id, entity.state);
            }
        }
        Commands::Get { entity_id } => {
            let states = client.get_states().await?;
            if let Some(entity) = states.iter().find(|s| s.entity_id == entity_id) {
                println!("{}", serde_json::to_string_pretty(entity)?);
            } else {
                eprintln!("Entity not found: {}", entity_id);
                std::process::exit(1);
            }
        }
        Commands::Search { pattern } => {
            let states = client.get_states().await?;
            let pattern_lower = pattern.to_lowercase();
            let matches: Vec<_> = states
                .iter()
                .filter(|s| {
                    s.entity_id.to_lowercase().contains(&pattern_lower)
                        || s.attributes
                            .to_string()
                            .to_lowercase()
                            .contains(&pattern_lower)
                })
                .collect();
            println!("Found {} entities matching '{}'", matches.len(), pattern);
            for entity in &matches {
                println!("  {} = {}", entity.entity_id, entity.state);
            }
        }
        Commands::Report { format } => {
            let states = client.get_states().await?;
            let report = generate_omada_report(&states);
            match format.as_str() {
                "json" => println!("{}", serde_json::to_string_pretty(&report)?),
                _ => print_markdown_report(&report),
            }
        }
        Commands::Omada(_) => unreachable!("Handled above"),
    }

    Ok(())
}

/// Omada device info extracted from HA entities
#[derive(Debug, serde::Serialize)]
struct OmadaDevice {
    name: String,
    device_type: String,
    mac: Option<String>,
    status: String,
    entity_count: usize,
    entities: Vec<String>,
}

#[derive(Debug, serde::Serialize)]
struct OmadaReport {
    generated_at: String,
    total_devices: usize,
    devices: Vec<OmadaDevice>,
}

fn generate_omada_report(states: &[ha_client::EntityState]) -> OmadaReport {
    use std::collections::HashMap;

    // Find entities that look like Omada devices
    // Key indicator: entity_picture contains tplink_omada, or entity_id matches known patterns
    // Exclude: *_associated_gateway (these are Flic button sensors, not Omada)

    // Group entities by likely device
    let mut devices: HashMap<String, Vec<&ha_client::EntityState>> = HashMap::new();

    for entity in states {
        let id_lower = entity.entity_id.to_lowercase();
        let attrs_str = entity.attributes.to_string().to_lowercase();

        // Skip non-Omada entities that happen to match patterns
        if id_lower.contains("associated_gateway") {
            continue;
        }

        // Check if this is an Omada-related entity
        let is_omada = attrs_str.contains("tplink_omada")
            || (id_lower.contains("gateway")
                && (id_lower.starts_with("sensor.gateway")
                    || id_lower.starts_with("update.gateway")
                    || id_lower.starts_with("switch.gateway")
                    || id_lower.starts_with("binary_sensor.gateway")))
            || id_lower.contains("poe_switch")
            || (id_lower.contains("_ap_") && attrs_str.contains("firmware"));

        if is_omada {
            // Extract device name from entity_id
            let device_name = extract_device_name(&entity.entity_id);
            devices.entry(device_name).or_default().push(entity);
        }
    }

    // Convert to OmadaDevice structs
    let mut device_list: Vec<OmadaDevice> = devices
        .into_iter()
        .map(|(name, entities)| {
            let device_type = infer_device_type(&name, &entities);
            let mac = extract_mac(&name);
            let status = infer_status(&entities);
            let entity_ids: Vec<String> = entities.iter().map(|e| e.entity_id.clone()).collect();

            OmadaDevice {
                name,
                device_type,
                mac,
                status,
                entity_count: entity_ids.len(),
                entities: entity_ids,
            }
        })
        .collect();

    device_list.sort_by(|a, b| a.device_type.cmp(&b.device_type).then(a.name.cmp(&b.name)));

    OmadaReport {
        generated_at: chrono::Utc::now().to_rfc3339(),
        total_devices: device_list.len(),
        devices: device_list,
    }
}

fn extract_device_name(entity_id: &str) -> String {
    // Remove domain prefix
    let name = entity_id.split('.').nth(1).unwrap_or(entity_id);

    // Remove common suffixes
    let suffixes = [
        "_firmware",
        "_device_status",
        "_cpu_usage",
        "_memory_usage",
        "_port_1_poe",
        "_port_2_poe",
        "_port_3_poe",
        "_port_4_poe",
        "_port_5_poe",
        "_port_6_poe",
        "_port_7_poe",
        "_port_8_poe",
        "_port_9_poe",
        "_port_10_poe",
        "_port_11_poe",
        "_port_12_poe",
        "_port_13_poe",
        "_port_14_poe",
        "_port_15_poe",
        "_port_16_poe",
        "_port_17_poe",
        "_port_18_poe",
        "_port_19_poe",
        "_port_20_poe",
        "_port_21_poe",
        "_port_22_poe",
        "_port_23_poe",
        "_port_24_poe",
        "_port_1_internet",
        "_port_2_internet",
    ];

    let mut result = name.to_string();
    for suffix in suffixes {
        if let Some(stripped) = result.strip_suffix(suffix) {
            result = stripped.to_string();
            break;
        }
    }

    // Handle _port_N patterns more generically
    if let Some(idx) = result.find("_port_") {
        result = result[..idx].to_string();
    }

    result
}

fn extract_mac(name: &str) -> Option<String> {
    // MAC pattern: xx_xx_xx_xx_xx_xx
    let parts: Vec<&str> = name.split('_').collect();
    if parts.len() >= 6 {
        // Check if first 6 parts look like hex
        let potential_mac: Vec<&str> = parts.iter().take(6).copied().collect();
        if potential_mac
            .iter()
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
        {
            return Some(potential_mac.join(":").to_uppercase());
        }
    }
    None
}

fn infer_device_type(name: &str, _entities: &[&ha_client::EntityState]) -> String {
    let name_lower = name.to_lowercase();
    if name_lower.contains("gateway") {
        "Gateway".to_string()
    } else if name_lower.contains("poe_switch") || name_lower.contains("switch") {
        "Switch".to_string()
    } else if name_lower.contains("_ap") || name_lower.contains("ap_") {
        "Access Point".to_string()
    } else {
        "Unknown".to_string()
    }
}

fn infer_status(entities: &[&ha_client::EntityState]) -> String {
    let unavailable_count = entities.iter().filter(|e| e.state == "unavailable").count();
    if unavailable_count == entities.len() {
        "Unavailable".to_string()
    } else if unavailable_count > 0 {
        "Partial".to_string()
    } else {
        "Available".to_string()
    }
}

fn print_markdown_report(report: &OmadaReport) {
    println!("# Omada Hardware Inventory");
    println!();
    println!("> Generated: {}", report.generated_at);
    println!();
    println!("## Summary");
    println!();
    println!("Total devices: {}", report.total_devices);
    println!();

    // Group by type
    let mut by_type: std::collections::HashMap<&str, Vec<&OmadaDevice>> =
        std::collections::HashMap::new();
    for device in &report.devices {
        by_type.entry(&device.device_type).or_default().push(device);
    }

    println!("| Type | Count |");
    println!("|------|-------|");
    for (dtype, devices) in &by_type {
        println!("| {} | {} |", dtype, devices.len());
    }
    println!();

    println!("## Devices");
    println!();
    println!("| Name | Type | MAC | Status | Entities |");
    println!("|------|------|-----|--------|----------|");
    for device in &report.devices {
        let mac = device.mac.as_deref().unwrap_or("-");
        println!(
            "| {} | {} | {} | {} | {} |",
            device.name, device.device_type, mac, device.status, device.entity_count
        );
    }
}

// ============================================================================
// Omada Controller commands
// ============================================================================

async fn handle_omada_command(client: OmadaClient, cmd: OmadaCommands) -> anyhow::Result<()> {
    match cmd {
        OmadaCommands::Devices { format } => {
            let devices = client.get_devices().await?;
            match format.as_str() {
                "json" => println!("{}", serde_json::to_string_pretty(&devices)?),
                _ => print_omada_devices_markdown(&devices),
            }
        }
        OmadaCommands::Clients {
            format,
            wireless,
            wired,
        } => {
            let mut clients = client.get_clients().await?;

            // Apply filters
            if wireless {
                clients.retain(|c| c.wireless);
            } else if wired {
                clients.retain(|c| !c.wireless);
            }

            match format.as_str() {
                "json" => println!("{}", serde_json::to_string_pretty(&clients)?),
                _ => print_omada_clients_markdown(&clients),
            }
        }
        OmadaCommands::Alerts {
            format,
            days,
            active,
        } => {
            let mut alerts = client.get_alerts(Some(days)).await?;

            // Filter to only active (unresolved) alerts if requested
            if active {
                alerts.retain(|a| !a.resolved);
            }

            match format.as_str() {
                "json" => println!("{}", serde_json::to_string_pretty(&alerts)?),
                _ => print_omada_alerts_markdown(&alerts, days),
            }
        }
        OmadaCommands::Report { format, days } => {
            // Fetch all data in parallel
            let (devices_result, clients_result, alerts_result) = tokio::join!(
                client.get_devices(),
                client.get_clients(),
                client.get_alerts(Some(days))
            );

            let devices = devices_result?;
            let clients = clients_result?;
            let alerts = alerts_result?;

            match format.as_str() {
                "json" => {
                    let report = NetworkStatusReport {
                        generated_at: chrono::Utc::now().to_rfc3339(),
                        alert_days: days,
                        devices,
                        clients,
                        alerts,
                    };
                    println!("{}", serde_json::to_string_pretty(&report)?);
                }
                _ => print_omada_report_markdown(&devices, &clients, &alerts, days),
            }
        }
        OmadaCommands::Sites => {
            let sites = client.get_sites().await?;
            println!("Found {} sites:", sites.len());
            for site in &sites {
                println!("  {} (ID: {})", site.name, site.site_id);
            }
        }
        OmadaCommands::DebugSites => {
            let raw = client.debug_sites_raw().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::DebugDevices => {
            let raw = client.debug_devices_raw().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::DebugClients => {
            let raw = client.debug_clients_raw().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
    }
    Ok(())
}

fn print_omada_devices_markdown(devices: &[ha_client::OmadaDevice]) {
    println!("# Omada Controller Devices");
    println!();
    println!("> Generated: {}", chrono::Utc::now().to_rfc3339());
    println!();
    println!("## Summary");
    println!();
    println!("Total devices: {}", devices.len());
    println!();

    // Count by type
    let mut by_type: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for device in devices {
        *by_type.entry(device.device_type_str()).or_default() += 1;
    }

    println!("| Type | Count |");
    println!("|------|-------|");
    for (dtype, count) in &by_type {
        println!("| {} | {} |", dtype, count);
    }
    println!();

    // Count by status
    let mut by_status: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for device in devices {
        *by_status.entry(device.status_str()).or_default() += 1;
    }

    println!("| Status | Count |");
    println!("|--------|-------|");
    for (status, count) in &by_status {
        println!("| {} | {} |", status, count);
    }
    println!();

    println!("## Devices");
    println!();
    println!("| Name | Type | Model | Status | IP | Firmware | Uptime |");
    println!("|------|------|-------|--------|-----|----------|--------|");
    for device in devices {
        println!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            device.name,
            device.device_type_str(),
            device.model,
            device.status_str(),
            device.ip.as_deref().unwrap_or("-"),
            device.firmware_version.as_deref().unwrap_or("-"),
            device.uptime_str(),
        );
    }
}

fn print_omada_clients_markdown(clients: &[ha_client::OmadaClientInfo]) {
    println!("# Connected Clients");
    println!();
    println!("> Generated: {}", chrono::Utc::now().to_rfc3339());
    println!();
    println!("## Summary");
    println!();
    println!("Total clients: {}", clients.len());
    println!();

    // Count by connection type
    let wireless_count = clients.iter().filter(|c| c.wireless).count();
    let wired_count = clients.len() - wireless_count;

    println!("| Connection | Count |");
    println!("|------------|-------|");
    println!("| Wireless | {} |", wireless_count);
    println!("| Wired | {} |", wired_count);
    println!();

    println!("## Clients");
    println!();
    println!("| Name | MAC | IP | Type | Connected Via | Vendor |");
    println!("|------|-----|-----|------|---------------|--------|");
    for client in clients {
        println!(
            "| {} | {} | {} | {} | {} | {} |",
            client.display_name(),
            client.mac,
            client.ip.as_deref().unwrap_or("-"),
            client.connection_type(),
            client.connected_via(),
            client.vendor.as_deref().unwrap_or("-"),
        );
    }
}

fn print_omada_alerts_markdown(alerts: &[ha_client::OmadaAlert], days: u32) {
    println!("# Controller Alerts");
    println!();
    println!("> Generated: {}", chrono::Utc::now().to_rfc3339());
    println!("> Time range: last {} days", days);
    println!();
    println!("## Summary");
    println!();
    println!("Total alerts: {}", alerts.len());

    let active_count = alerts.iter().filter(|a| !a.resolved).count();
    let resolved_count = alerts.len() - active_count;

    println!();
    println!("| Status | Count |");
    println!("|--------|-------|");
    println!("| Active | {} |", active_count);
    println!("| Resolved | {} |", resolved_count);
    println!();

    if alerts.is_empty() {
        println!("No alerts found.");
        return;
    }

    println!("## Alerts");
    println!();
    println!("| Time | Module | Type | Status | Device | Message |");
    println!("|------|--------|------|--------|--------|---------|");
    for alert in alerts {
        println!(
            "| {} | {} | {} | {} | {} | {} |",
            alert.timestamp_str(),
            alert.module.as_deref().unwrap_or("-"),
            alert.alert_type.as_deref().unwrap_or("-"),
            alert.status_str(),
            alert.device_name.as_deref().unwrap_or("-"),
            alert.content.as_deref().unwrap_or("-"),
        );
    }
}

// ============================================================================
// Network Status Report (consolidated)
// ============================================================================

/// Consolidated network status report for JSON output.
#[derive(Debug, serde::Serialize)]
struct NetworkStatusReport {
    generated_at: String,
    alert_days: u32,
    devices: Vec<ha_client::OmadaDevice>,
    clients: Vec<ha_client::OmadaClientInfo>,
    alerts: Vec<ha_client::OmadaAlert>,
}

fn print_omada_report_markdown(
    devices: &[ha_client::OmadaDevice],
    clients: &[ha_client::OmadaClientInfo],
    alerts: &[ha_client::OmadaAlert],
    days: u32,
) {
    println!("# Network Status Report");
    println!();
    println!("> Generated: {}", chrono::Utc::now().to_rfc3339());
    println!();

    // ========================================================================
    // Devices Section
    // ========================================================================
    println!("## Devices");
    println!();
    println!("Total devices: {}", devices.len());
    println!();

    // Count by type
    let mut by_type: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for device in devices {
        *by_type.entry(device.device_type_str()).or_default() += 1;
    }

    println!("| Type | Count |");
    println!("|------|-------|");
    for (dtype, count) in &by_type {
        println!("| {} | {} |", dtype, count);
    }
    println!();

    // Count by status
    let mut by_status: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for device in devices {
        *by_status.entry(device.status_str()).or_default() += 1;
    }

    println!("| Status | Count |");
    println!("|--------|-------|");
    for (status, count) in &by_status {
        println!("| {} | {} |", status, count);
    }
    println!();

    println!("| Name | Type | Model | Status | IP | Firmware | Uptime |");
    println!("|------|------|-------|--------|-----|----------|--------|");
    for device in devices {
        println!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            device.name,
            device.device_type_str(),
            device.model,
            device.status_str(),
            device.ip.as_deref().unwrap_or("-"),
            device.firmware_version.as_deref().unwrap_or("-"),
            device.uptime_str(),
        );
    }
    println!();

    // ========================================================================
    // Clients Section
    // ========================================================================
    println!("## Clients");
    println!();
    println!("Total clients: {}", clients.len());
    println!();

    // Count by connection type
    let wireless_count = clients.iter().filter(|c| c.wireless).count();
    let wired_count = clients.len() - wireless_count;

    println!("| Connection | Count |");
    println!("|------------|-------|");
    println!("| Wireless | {} |", wireless_count);
    println!("| Wired | {} |", wired_count);
    println!();

    // Top 10 clients by traffic
    let mut clients_by_traffic: Vec<_> = clients.iter().collect();
    clients_by_traffic.sort_by(|a, b| {
        let a_traffic = a.traffic_down.unwrap_or(0) + a.traffic_up.unwrap_or(0);
        let b_traffic = b.traffic_down.unwrap_or(0) + b.traffic_up.unwrap_or(0);
        b_traffic.cmp(&a_traffic)
    });

    println!("### Top 10 by Traffic");
    println!();
    println!("| Name | Type | Connected Via | Download | Upload |");
    println!("|------|------|---------------|----------|--------|");
    for client in clients_by_traffic.iter().take(10) {
        let down = format_bytes(client.traffic_down.unwrap_or(0));
        let up = format_bytes(client.traffic_up.unwrap_or(0));
        println!(
            "| {} | {} | {} | {} | {} |",
            client.display_name(),
            client.connection_type(),
            client.connected_via(),
            down,
            up,
        );
    }
    println!();

    // ========================================================================
    // Alerts Section
    // ========================================================================
    println!("## Alerts");
    println!();
    println!("> Time range: last {} days", days);
    println!();

    let active_alerts: Vec<_> = alerts.iter().filter(|a| !a.resolved).collect();

    if active_alerts.is_empty() {
        println!("No active alerts.");
    } else {
        println!("Active alerts: {}", active_alerts.len());
        println!();
        println!("| Time | Module | Type | Device | Message |");
        println!("|------|--------|------|--------|---------|");
        for alert in &active_alerts {
            println!(
                "| {} | {} | {} | {} | {} |",
                alert.timestamp_str(),
                alert.module.as_deref().unwrap_or("-"),
                alert.alert_type.as_deref().unwrap_or("-"),
                alert.device_name.as_deref().unwrap_or("-"),
                alert.content.as_deref().unwrap_or("-"),
            );
        }
    }
}

/// Format bytes as human-readable string.
fn format_bytes(bytes: i64) -> String {
    const KB: i64 = 1024;
    const MB: i64 = KB * 1024;
    const GB: i64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
