//! CLI for querying Home Assistant.

use clap::{Parser, Subcommand};
use ha_client::{
    HomeAssistantClient, OmadaClient, lan_network_to_update_vo, openapi_types, redact_secrets,
    ssid_detail_to_basic_config,
};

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
    /// Show site roaming settings (OpenAPI GET)
    Roaming,
    /// Show site band steering settings (OpenAPI GET)
    BandSteering,
    /// List WLAN groups (OpenAPI GET)
    Wlans,
    /// List SSIDs in a WLAN group (defaults to first WLAN if --wlan-id omitted)
    Ssids {
        /// WLAN group ID
        #[arg(long)]
        wlan_id: Option<String>,
    },
    /// Show detailed SSID config with passphrases redacted (OpenAPI GET)
    Ssid {
        /// WLAN group ID
        wlan_id: String,
        /// SSID ID
        ssid_id: String,
    },
    /// Show live radio details for an AP (OpenAPI GET)
    ApRadios {
        /// AP MAC address (e.g. AA-BB-CC-DD-EE-FF)
        ap_mac: String,
    },
    /// Show editable radio configuration for an AP (OpenAPI GET)
    ApRadioConfig {
        /// AP MAC address (e.g. AA-BB-CC-DD-EE-FF)
        ap_mac: String,
    },
    /// List LAN networks & DHCP configuration (OpenAPI GET)
    LanNetworks,
    /// Show a single LAN network detail (OpenAPI GET)
    LanNetwork {
        /// LAN network ID
        network_id: String,
    },
    /// Capture a redacted JSON snapshot of roaming, band steering, SSIDs, AP radios, and LANs
    Snapshot,
    /// Update site roaming settings (dry-run by default; pass --apply to mutate)
    SetRoaming {
        #[arg(long)]
        fast_roaming: Option<bool>,
        #[arg(long)]
        ai_roaming: Option<bool>,
        #[arg(long)]
        non_stick_roaming: Option<bool>,
        #[arg(long)]
        dual_band_11k: Option<bool>,
        #[arg(long)]
        force_disassociation: Option<bool>,
        /// Actually apply the change to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Update site band steering mode (0=Disable, 1=Prefer 5G/6G, 2=Balance; dry-run by default)
    SetBandSteering {
        /// 0: Disable, 1: Prefer 5GHz/6GHz, 2: Balance
        #[arg(long)]
        mode: i32,
        /// Actually apply the change to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Toggle 802.11r on an SSID via typed read-modify-write preserving PSK (dry-run by default)
    SetSsid11r {
        /// WLAN group ID
        wlan_id: String,
        /// SSID ID
        ssid_id: String,
        /// Desired 802.11r state (true/false)
        #[arg(long, action = clap::ArgAction::Set)]
        enable11r: bool,
        /// Actually apply the change to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Update SSID multicast-to-unicast settings via read-modify-write (dry-run by default)
    SetSsidMulticast {
        /// WLAN group ID
        wlan_id: String,
        /// SSID ID
        ssid_id: String,
        #[arg(long)]
        multicast_enable: Option<bool>,
        #[arg(long)]
        arp_cast_enable: Option<bool>,
        #[arg(long)]
        ipv6_cast_enable: Option<bool>,
        #[arg(long)]
        filter_enable: Option<bool>,
        #[arg(long)]
        channel_util: Option<i32>,
        /// Actually apply the change to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Update one band of an AP's radio config via typed read-modify-write (dry-run by default)
    SetApRadio {
        /// AP MAC address (e.g. AA-BB-CC-DD-EE-FF)
        ap_mac: String,
        /// Radio band: 2g, 5g, or 6g
        #[arg(long)]
        band: String,
        /// Channel index (e.g. "0" for Auto, or device channel index string)
        #[arg(long)]
        channel: Option<String>,
        /// Channel width code: 2=20MHz, 3=40MHz, 5=80MHz, 7=160MHz, 10=320MHz
        #[arg(long)]
        channel_width: Option<String>,
        /// Frequency in MHz (keep aligned with channel when changing channels)
        #[arg(long)]
        freq: Option<i32>,
        /// Custom TX power in dBm
        #[arg(long)]
        tx_power: Option<i32>,
        /// TX power level: 0=Low, 1=Medium, 2=High, 3=Custom, 4=Auto
        #[arg(long)]
        tx_power_level: Option<i32>,
        /// Actually apply the change to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Update LAN DHCP lease time and/or IP range via typed read-modify-write (dry-run by default)
    SetLanDhcp {
        /// LAN network ID
        network_id: String,
        /// Lease time in minutes (2..=2880)
        #[arg(long)]
        lease_time: Option<i32>,
        /// DHCP pool start IP (e.g. 192.168.1.10)
        #[arg(long)]
        start_ip: Option<String>,
        /// DHCP pool end IP (e.g. 192.168.1.254)
        #[arg(long)]
        end_ip: Option<String>,
        /// Actually apply the change to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// List DHCP reservations (OpenAPI GET)
    DhcpReservations,
    /// Create or update a DHCP reservation by MAC (dry-run by default; pass --apply to mutate)
    SetDhcpReservation {
        /// Client MAC address (e.g. AA-BB-CC-DD-EE-FF)
        mac: String,
        /// Reserved IPv4 address (e.g. 192.168.1.20)
        #[arg(long)]
        ip: String,
        /// Optional human-readable description (1..=128 chars)
        #[arg(long)]
        description: Option<String>,
        /// LAN network ID (defaults to existing entry's netId or first site LAN network)
        #[arg(long)]
        net_id: Option<String>,
        /// Enable or disable the reservation (default: true)
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        status: bool,
        /// Actually apply the reservation to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Delete a DHCP reservation by MAC (dry-run by default; pass --apply to mutate)
    DeleteDhcpReservation {
        /// Client MAC address (e.g. AA-BB-CC-DD-EE-FF)
        mac: String,
        /// Actually apply the deletion to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Delete an SSID from a WLAN group (dry-run by default; refuses if active clients are attached unless --force)
    DeleteSsid {
        /// SSID ID
        ssid_id: String,
        /// WLAN group ID (defaults to first WLAN group if omitted)
        #[arg(long)]
        wlan_id: Option<String>,
        /// Allow deletion even if active clients are currently connected to this SSID
        #[arg(long)]
        force: bool,
        /// Actually apply the deletion to the controller (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Force a wireless client to reconnect so it refreshes its DHCP lease (dry-run by default)
    ReconnectClient {
        /// Client MAC address (e.g. AA-BB-CC-DD-EE-FF)
        mac: String,
        /// Actually apply the reconnect (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Forget/delete a known client record from Omada (dry-run by default)
    ForgetClient {
        /// Client MAC address (e.g. AA-BB-CC-DD-EE-FF)
        mac: String,
        /// Actually delete the client record (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
    /// Reboot an adopted Omada device (AP, switch, or gateway; dry-run by default)
    RebootDevice {
        /// Device MAC address (e.g. AA-BB-CC-DD-EE-FF)
        mac: String,
        /// Actually reboot the device (default is dry-run)
        #[arg(long)]
        apply: bool,
    },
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
        OmadaCommands::Roaming => {
            let raw = client.get_roaming_setting().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::BandSteering => {
            let raw = client.get_band_steering_setting().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::Wlans => {
            let raw = client.get_wlans().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::Ssids { wlan_id } => {
            let wlan_id = match wlan_id {
                Some(id) => id,
                None => {
                    let wlans = client.get_wlans().await?;
                    wlans
                        .as_array()
                        .and_then(|arr| arr.first())
                        .and_then(|w| w.get("wlanId").or_else(|| w.get("id")))
                        .and_then(|v| v.as_str())
                        .map(String::from)
                        .ok_or_else(|| anyhow::anyhow!("No WLAN groups found"))?
                }
            };
            let mut raw = client.get_ssids(&wlan_id).await?;
            redact_secrets(&mut raw);
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::Ssid { wlan_id, ssid_id } => {
            let mut raw = client.get_ssid_detail(&wlan_id, &ssid_id).await?;
            redact_secrets(&mut raw);
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::ApRadios { ap_mac } => {
            let raw = client.get_ap_radios(&ap_mac).await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::ApRadioConfig { ap_mac } => {
            let raw = client.get_ap_radio_config(&ap_mac).await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::LanNetworks => {
            let raw = client.get_lan_networks().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::LanNetwork { network_id } => {
            let raw = client.get_lan_network(&network_id).await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::Snapshot => {
            let snap = client.get_config_snapshot().await?;
            println!("{}", serde_json::to_string_pretty(&snap)?);
        }
        OmadaCommands::SetRoaming {
            fast_roaming,
            ai_roaming,
            non_stick_roaming,
            dual_band_11k,
            force_disassociation,
            apply,
        } => {
            let before = client.get_roaming_setting().await?;
            let mut body: openapi_types::SiteRoamingSetting = if before.get("roaming").is_some() {
                serde_json::from_value(before.clone())?
            } else {
                openapi_types::SiteRoamingSetting {
                    roaming: serde_json::from_value(before.clone())?,
                }
            };

            if let Some(v) = fast_roaming {
                body.roaming.fast_roaming_enable = v;
            }
            if let Some(v) = ai_roaming {
                body.roaming.ai_roaming_enable = v;
            }
            if let Some(v) = non_stick_roaming {
                body.roaming.non_stick_roaming_enable = Some(v);
            }
            if let Some(v) = dual_band_11k {
                body.roaming.dual_band11k_report_enable = Some(v);
            }
            if let Some(v) = force_disassociation {
                body.roaming.force_disassociation_enable = Some(v);
            }

            let payload = serde_json::to_value(&body)?;
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "before": before,
                        "payload": payload,
                    }))?
                );
            } else {
                let response = client.update_roaming_setting(&body).await?;
                let after = client.get_roaming_setting().await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "before": before,
                        "payload": payload,
                        "response": response,
                        "after": after,
                    }))?
                );
            }
        }
        OmadaCommands::SetBandSteering { mode, apply } => {
            if !(0..=2).contains(&mode) {
                anyhow::bail!("--mode must be 0 (Disable), 1 (Prefer 5G/6G), or 2 (Balance)");
            }
            let before = client.get_band_steering_setting().await?;
            let body = openapi_types::SiteBandSteeringSetting {
                band_steering_for_multi_band: Some(openapi_types::BandSteeringMultiBandVo { mode }),
            };
            let payload = serde_json::to_value(&body)?;
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "before": before,
                        "payload": payload,
                    }))?
                );
            } else {
                let response = client.update_band_steering_setting(&body).await?;
                let after = client.get_band_steering_setting().await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "before": before,
                        "payload": payload,
                        "response": response,
                        "after": after,
                    }))?
                );
            }
        }
        OmadaCommands::SetSsid11r {
            wlan_id,
            ssid_id,
            enable11r,
            apply,
        } => {
            let before_raw = client.get_ssid_detail(&wlan_id, &ssid_id).await?;
            let mut body = ssid_detail_to_basic_config(&before_raw)?;
            body.enable11r = enable11r;

            let mut before_redacted = before_raw;
            redact_secrets(&mut before_redacted);
            let mut payload_redacted = serde_json::to_value(&body)?;
            redact_secrets(&mut payload_redacted);

            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "before": before_redacted,
                        "payload": payload_redacted,
                    }))?
                );
            } else {
                let response = client
                    .update_ssid_basic_config(&wlan_id, &ssid_id, &body)
                    .await?;
                let mut after_redacted = client.get_ssid_detail(&wlan_id, &ssid_id).await?;
                redact_secrets(&mut after_redacted);
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "before": before_redacted,
                        "payload": payload_redacted,
                        "response": response,
                        "after": after_redacted,
                    }))?
                );
            }
        }
        OmadaCommands::SetSsidMulticast {
            wlan_id,
            ssid_id,
            multicast_enable,
            arp_cast_enable,
            ipv6_cast_enable,
            filter_enable,
            channel_util,
            apply,
        } => {
            let before_raw = client.get_ssid_detail(&wlan_id, &ssid_id).await?;
            let mc_source = before_raw
                .get("multiCast")
                .or_else(|| before_raw.get("multiCastSetting"))
                .cloned()
                .unwrap_or_else(|| before_raw.clone());
            let mut body: openapi_types::UpdateSsidMultiCastOpenApiVo =
                serde_json::from_value(mc_source.clone())?;

            if let Some(v) = multicast_enable {
                body.multi_cast_enable = v;
            }
            if let Some(v) = arp_cast_enable {
                body.arp_cast_enable = v;
            }
            if let Some(v) = ipv6_cast_enable {
                body.ipv6_cast_enable = v;
            }
            if let Some(v) = filter_enable {
                body.filter_enable = v;
            }
            if let Some(v) = channel_util {
                body.channel_util = v;
            }

            let payload = serde_json::to_value(&body)?;
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "before": mc_source,
                        "payload": payload,
                    }))?
                );
            } else {
                let response = client
                    .update_ssid_multicast_config(&wlan_id, &ssid_id, &body)
                    .await?;
                let after_raw = client.get_ssid_detail(&wlan_id, &ssid_id).await?;
                let after_mc = after_raw
                    .get("multiCast")
                    .or_else(|| after_raw.get("multiCastSetting"))
                    .cloned()
                    .unwrap_or(after_raw);
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "before": mc_source,
                        "payload": payload,
                        "response": response,
                        "after": after_mc,
                    }))?
                );
            }
        }
        OmadaCommands::SetApRadio {
            ap_mac,
            band,
            channel,
            channel_width,
            freq,
            tx_power,
            tx_power_level,
            apply,
        } => {
            let before = client.get_ap_radio_config(&ap_mac).await?;
            let mut body: openapi_types::ApRadiosConfig = serde_json::from_value(before.clone())?;

            let target = match band.to_ascii_lowercase().as_str() {
                "2g" => body
                    .radio_setting2g
                    .as_mut()
                    .ok_or_else(|| anyhow::anyhow!("AP {} has no radioSetting2g", ap_mac))?,
                "5g" => body
                    .radio_setting5g
                    .as_mut()
                    .ok_or_else(|| anyhow::anyhow!("AP {} has no radioSetting5g", ap_mac))?,
                "6g" => body
                    .radio_setting6g
                    .as_mut()
                    .ok_or_else(|| anyhow::anyhow!("AP {} has no radioSetting6g", ap_mac))?,
                other => anyhow::bail!("Unsupported --band '{}': expected 2g, 5g, or 6g", other),
            };

            if let Some(ch) = channel {
                target.channel = Some(ch);
            }
            if let Some(cw) = channel_width {
                target.channel_width = Some(cw);
            }
            if let Some(f) = freq {
                target.freq = Some(f);
            }
            if let Some(p) = tx_power {
                target.tx_power = Some(p);
            }
            if let Some(lvl) = tx_power_level {
                target.tx_power_level = Some(lvl);
            }

            let payload = serde_json::to_value(&body)?;
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "before": before,
                        "payload": payload,
                    }))?
                );
            } else {
                let response = client.modify_ap_radio_config(&ap_mac, &body).await?;
                let after = client.get_ap_radio_config(&ap_mac).await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "before": before,
                        "payload": payload,
                        "response": response,
                        "after": after,
                    }))?
                );
            }
        }
        OmadaCommands::SetLanDhcp {
            network_id,
            lease_time,
            start_ip,
            end_ip,
            apply,
        } => {
            if let Some(lt) = lease_time
                && !(2..=2880).contains(&lt)
            {
                anyhow::bail!("--lease-time must be between 2 and 2880 minutes");
            }
            let before = client.get_lan_network(&network_id).await?;
            let mut body = lan_network_to_update_vo(&before)?;

            let dhcp = body
                .dhcp_settings_vo
                .as_mut()
                .ok_or_else(|| anyhow::anyhow!("LAN {} has no dhcpSettingsVO", network_id))?;

            if let Some(lt) = lease_time {
                dhcp.leasetime = Some(lt);
            }
            if let Some(s) = start_ip {
                dhcp.ipaddr_start = Some(s);
            }
            if let Some(e) = end_ip {
                dhcp.ipaddr_end = Some(e);
            }

            let payload = serde_json::to_value(&body)?;
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "before": before,
                        "payload": payload,
                    }))?
                );
            } else {
                let response = client.modify_lan_network(&network_id, &body).await?;
                let after = client.get_lan_network(&network_id).await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "before": before,
                        "payload": payload,
                        "response": response,
                        "after": after,
                    }))?
                );
            }
        }
        OmadaCommands::DhcpReservations => {
            let raw = client.get_dhcp_reservations().await?;
            println!("{}", serde_json::to_string_pretty(&raw)?);
        }
        OmadaCommands::SetDhcpReservation {
            mac,
            ip,
            description,
            net_id,
            status,
            apply,
        } => {
            let mac_norm = mac.to_ascii_uppercase().replace(':', "-");
            let grid = client.get_dhcp_reservations().await?;
            let entries = grid
                .get("data")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            if let Some(conflict) = entries.iter().find(|item| {
                item.get("ip").and_then(|v| v.as_str()) == Some(ip.as_str())
                    && !item
                        .get("mac")
                        .and_then(|v| v.as_str())
                        .is_some_and(|m| m.eq_ignore_ascii_case(&mac_norm))
            }) {
                anyhow::bail!(
                    "IP {} is already reserved by another MAC ({}): {}",
                    ip,
                    conflict
                        .get("mac")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown"),
                    conflict
                );
            }

            let existing = entries
                .iter()
                .find(|item| {
                    item.get("mac")
                        .and_then(|v| v.as_str())
                        .is_some_and(|m| m.eq_ignore_ascii_case(&mac_norm))
                })
                .cloned();

            let resolved_net_id = match net_id {
                Some(id) => id,
                None => {
                    if let Some(id) = existing
                        .as_ref()
                        .and_then(|e| e.get("netId"))
                        .and_then(|v| v.as_str())
                    {
                        id.to_string()
                    } else {
                        let lans = client.get_lan_networks().await?;
                        lans.get("data")
                            .and_then(|v| v.as_array())
                            .and_then(|arr| arr.first())
                            .and_then(|n| n.get("id"))
                            .and_then(|v| v.as_str())
                            .map(String::from)
                            .ok_or_else(|| anyhow::anyhow!("No LAN networks found"))?
                    }
                }
            };

            let resolved_desc = description.or_else(|| {
                existing
                    .as_ref()
                    .and_then(|e| e.get("description"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from)
            });

            let body = ha_client::openapi_types::CreateDhcpReservationOpenApiVo {
                confirm_conflict: None,
                description: resolved_desc,
                ip: Some(ip.clone()),
                mac: mac_norm.clone(),
                net_id: resolved_net_id,
                options: Vec::new(),
                status,
            };

            let operation = if existing.is_some() {
                "modify"
            } else {
                "create"
            };
            let payload = serde_json::to_value(&body)?;

            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "operation": operation,
                        "mac": mac_norm,
                        "before": existing,
                        "payload": payload,
                    }))?
                );
            } else {
                let response = if existing.is_some() {
                    client.modify_dhcp_reservation(&mac_norm, &body).await?
                } else {
                    client.create_dhcp_reservation(&body).await?
                };
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "operation": operation,
                        "mac": mac_norm,
                        "before": existing,
                        "payload": payload,
                        "response": response,
                    }))?
                );
            }
        }
        OmadaCommands::DeleteDhcpReservation { mac, apply } => {
            let mac_norm = mac.to_ascii_uppercase().replace(':', "-");
            let grid = client.get_dhcp_reservations().await?;
            let existing = grid
                .get("data")
                .and_then(|v| v.as_array())
                .and_then(|arr| {
                    arr.iter().find(|item| {
                        item.get("mac")
                            .and_then(|v| v.as_str())
                            .is_some_and(|m| m.eq_ignore_ascii_case(&mac_norm))
                    })
                })
                .cloned();
            if existing.is_none() {
                anyhow::bail!("No DHCP reservation found for MAC {}", mac_norm);
            }
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "mac": mac_norm,
                        "before": existing,
                    }))?
                );
            } else {
                let response = client.delete_dhcp_reservation(&mac_norm).await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "mac": mac_norm,
                        "before": existing,
                        "response": response,
                    }))?
                );
            }
        }
        OmadaCommands::DeleteSsid {
            ssid_id,
            wlan_id,
            force,
            apply,
        } => {
            let wlan_id = match wlan_id {
                Some(id) => id,
                None => {
                    let wlans = client.get_wlans().await?;
                    wlans
                        .as_array()
                        .and_then(|arr| arr.first())
                        .and_then(|w| w.get("wlanId").or_else(|| w.get("id")))
                        .and_then(|v| v.as_str())
                        .map(String::from)
                        .ok_or_else(|| anyhow::anyhow!("No WLAN groups found"))?
                }
            };
            let mut detail = client.get_ssid_detail(&wlan_id, &ssid_id).await?;
            redact_secrets(&mut detail);
            let ssid_name = detail
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&ssid_id)
                .to_string();

            let active_clients: Vec<_> = client
                .get_clients()
                .await?
                .into_iter()
                .filter(|c| c.ssid.as_deref() == Some(ssid_name.as_str()))
                .map(|c| {
                    serde_json::json!({
                        "name": c.display_name(),
                        "mac": c.mac,
                        "ip": c.ip,
                    })
                })
                .collect();

            if !active_clients.is_empty() && !force {
                anyhow::bail!(
                    "Refusing to delete SSID '{}' ({}): {} active client(s) still connected: {}. Re-run with --force to override.",
                    ssid_name,
                    ssid_id,
                    active_clients.len(),
                    serde_json::to_string(&active_clients)?
                );
            }

            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "wlanId": wlan_id,
                        "ssidId": ssid_id,
                        "ssidName": ssid_name,
                        "activeClients": active_clients,
                        "before": detail,
                    }))?
                );
            } else {
                let response = client.delete_ssid(&wlan_id, &ssid_id).await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "wlanId": wlan_id,
                        "ssidId": ssid_id,
                        "ssidName": ssid_name,
                        "activeClients": active_clients,
                        "before": detail,
                        "response": response,
                    }))?
                );
            }
        }
        OmadaCommands::ReconnectClient { mac, apply } => {
            let mac_norm = mac.to_ascii_uppercase().replace(':', "-");
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "action": "reconnect_client",
                        "mac": mac_norm,
                    }))?
                );
            } else {
                let response = client.reconnect_client(&mac_norm).await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "action": "reconnect_client",
                        "mac": mac_norm,
                        "response": response,
                    }))?
                );
            }
        }
        OmadaCommands::ForgetClient { mac, apply } => {
            let mac_norm = mac.to_ascii_uppercase().replace(':', "-");
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "action": "forget_client",
                        "mac": mac_norm,
                    }))?
                );
            } else {
                let response = client.forget_client(&mac_norm).await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "action": "forget_client",
                        "mac": mac_norm,
                        "response": response,
                    }))?
                );
            }
        }
        OmadaCommands::RebootDevice { mac, apply } => {
            let mac_norm = mac.to_ascii_uppercase().replace(':', "-");
            if !apply {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": false,
                        "action": "reboot_device",
                        "mac": mac_norm,
                    }))?
                );
            } else {
                let response = client.reboot_device(&mac_norm).await?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "applied": true,
                        "action": "reboot_device",
                        "mac": mac_norm,
                        "response": response,
                    }))?
                );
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
