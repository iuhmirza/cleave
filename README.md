# Cleave

**Cleave** is a command-line interface (CLI) utility written in Rust that accepts a CIDR block (Classless Inter-Domain Routing) and generates a detailed report of the network's properties.

It is designed to help network engineers, developers, and students visualize subnet boundaries, calculate host capacities, and view the underlying binary representations of IP addresses.

## 📖 What is a CIDR Report?

A **CIDR Report** breaks down a compact network definition (like `192.168.1.0/24`) into its usable components.

In networking, an IP address combined with a prefix length (the `/24`) defines a "block" of addresses. However, not all addresses in that block are usable for devices. A report calculates:

1. **Network Address:** The identifier for the subnet itself (usually the first address).
2. **Broadcast Address:** The address used to communicate with everyone in that subnet (usually the last address).
3. **Netmask:** A bitmask that separates the network portion of the address from the host portion.
4. **Usable Range:** The actual pool of IP addresses that can be assigned to servers, computers, or routers.

## 🚀 Why is this useful?

* **Network Planning:** When architecting a VPC (Virtual Private Cloud) or an office network, you need to know exactly how many usable hosts a specific prefix length provides.
* **Security Auditing:** Helps determine if a specific IP address falls within a whitelisted CIDR block.
* **Debugging:** Solves common configuration errors, such as accidentally assigning a Broadcast address to a device (which will cause network failures).
* **Education:** With the `--binary` flag, it acts as a learning tool to visualize how subnet masking actually works at the bit-level.

## ⚙️ How the Program Works

The program is built using **Rust** for performance and safety. It utilizes the `clap` crate for argument parsing and the `ipnetwork` crate for the heavy mathematical lifting of IP calculations.

### The Logic Flow

1. **Input Parsing:** The tool accepts a string argument. It validates that the string follows the `IP/Prefix` format (e.g., `10.0.0.0/8`).
2. **Bitwise Calculation:**
* It converts the IP address into its integer representation (`u32` for IPv4, `u128` for IPv6).
* It applies bitwise operations using the **Netmask** to calculate the **Network Address** (all host bits set to 0) and the **Broadcast Address** (all host bits set to 1).


3. **Range Derivation:**
* **First Usable:** Network Address + 1.
* **Last Usable:** Broadcast Address - 1.


4. **Reporting:** It prints the calculated data to `stdout`.

## ⚠️ Interesting Edge Cases

Subnetting has specific mathematical quirks that this program handles explicitly:

### 1. The "/31" and "/32" Problem (IPv4)

Standard subnets require a Network address and a Broadcast address, consuming 2 IPs from the total pool.

* **Standard Subnet:** A `/24` has 256 IPs, but only 254 are usable.
* **Edge Case (/31):** Used for Point-to-Point links. Mathematically, it has 2 IPs. If we subtract Network and Broadcast, we are left with **0 usable hosts**. This tool correctly reports 0 usable hosts for `/31`, helping prevent configuration errors in standard environments.
* **Edge Case (/32):** A single IP address. Total hosts: 1, Usable: 0.

### 2. IPv6 Compatibility

The tool seamlessly handles IPv6.

* It utilizes `u128` integers to calculate the massive address spaces provided by IPv6.
* It handles similar edge cases for IPv6 point-to-point links (`/127`) and single hosts (`/128`).

## 🛠 Usage

### Prerequisites

* Rust and Cargo installed.

### Installation

```bash
cargo build --release

```

### Basic Command

Analyze a standard local network:

```bash
./target/release/cidr-slicer 192.168.1.0/24

```

**Output:**

```text
--- CIDR Report ---
Network:        192.168.1.0
Broadcast:      192.168.1.255
Netmask:        255.255.255.0
Total Hosts:    256
Usable Hosts:   254
Usable Range:   192.168.1.1 -> 192.168.1.254

```

### Binary Mode

View the binary structure (useful for visualizing how the Netmask "masks" the IP):

```bash
./target/release/cidr-slicer 10.0.0.0/16 --binary

```