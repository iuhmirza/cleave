use clap::Parser;
use ipnetwork::IpNetwork;
use std::net::IpAddr;
use std::process;

#[derive(Parser)]
#[command(name = "CIDR Slicer")]
#[command(about = "Parses CIDR blocks and outputs subnet details", long_about = None)]
struct Args {
    /// The IP/CIDR string (e.g., 192.168.1.0/24)
    cidr: String,

    /// Show binary representation of address and mask
    #[arg(short, long)]
    binary: bool,
}

struct CidrReport {
    network_addr: IpAddr,
    broadcast: IpAddr,
    first_usable: Option<IpAddr>,
    last_usable: Option<IpAddr>,
    total_hosts: u128,
    usable_hosts: u128,
    netmask: IpAddr,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = Args::parse();

    let net: IpNetwork = args.cidr.parse().map_err(|_| {
        format!("Invalid CIDR format: '{}'. Ensure it follows IP/Prefix format (e.g., 192.168.1.0/24)", args.cidr)
    })?;

    let report = analyze_cidr(net);

    print_cidr_report(&report, args.binary);

    Ok(())
}

fn analyze_cidr(net: IpNetwork) -> CidrReport {
    let network_addr = net.network();
    let broadcast = net.broadcast();
    let netmask = net.mask();
    
    // Determine usability based on IP version and prefix size
    let (first_usable, last_usable, total_hosts, usable_hosts) = match net {
        IpNetwork::V4(netv4) => {
            let total = netv4.size() as u128;
            // /31 and /32 have special rules (usually no usable hosts in standard context)
            if netv4.prefix() >= 31 {
                (None, None, total, 0)
            } else {
                let net_u32: u32 = netv4.network().into();
                let broad_u32: u32 = netv4.broadcast().into();
                (
                    Some(IpAddr::V4((net_u32 + 1).into())),
                    Some(IpAddr::V4((broad_u32 - 1).into())),
                    total,
                    total.saturating_sub(2),
                )
            }
        }
        IpNetwork::V6(netv6) => {
            let total = netv6.size();
            // IPv6 point-to-point /127 or single host /128
            if netv6.prefix() >= 127 {
                (None, None, total, 0)
            } else {
                let net_u128: u128 = netv6.network().into();
                let broad_u128: u128 = netv6.broadcast().into();
                (
                    Some(IpAddr::V6((net_u128 + 1).into())),
                    Some(IpAddr::V6((broad_u128 - 1).into())),
                    total,
                    total.saturating_sub(2),
                )
            }
        }
    };

    CidrReport {
        network_addr,
        broadcast,
        first_usable,
        last_usable,
        total_hosts,
        usable_hosts,
        netmask,
    }
}

fn print_cidr_report(report: &CidrReport, show_binary: bool) {
    println!("--- CIDR Report ---");
    println!("{:<15} {}", "Network:", report.network_addr);
    println!("{:<15} {}", "Broadcast:", report.broadcast);
    println!("{:<15} {}", "Netmask:", report.netmask);
    println!("{:<15} {}", "Total Hosts:", report.total_hosts);
    println!("{:<15} {}", "Usable Hosts:", report.usable_hosts);
    
    if let (Some(first), Some(last)) = (report.first_usable, report.last_usable) {
         println!("{:<15} {} -> {}", "Usable Range:", first, last);
    } else {
         println!("{:<15} N/A (Point-to-point or Single Host)", "Usable Range:");
    }

    if show_binary {
        print_binary_section(report);
    }
}

fn print_binary_section(report: &CidrReport) {
    todo!()
}

fn to_binary_string(ip: &IpAddr) -> String {
    match ip {
        IpAddr::V4(addr) => addr.octets()
            .iter()
            .map(|o| format!("{:08b}", o))
            .collect::<Vec<String>>()
            .join("."),
        IpAddr::V6(addr) => addr.segments()
            .iter()
            .map(|s| format!("{:016b}", s))
            .collect::<Vec<String>>()
            .join(":"),
    }
}