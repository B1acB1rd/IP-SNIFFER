# IP-SNIFFER
Here’s a description you can use for your project:



## IP Sniffer (Rust TCP Port Scanner)

**IP Sniffer** is a simple, fast, and multithreaded TCP port scanner written in Rust. It allows users to scan all TCP ports on a given IPv4 or IPv6 address to discover which ports are open.

### Features

- Scans all 65,535 TCP ports on a target IP address.
- Multithreaded: Specify the number of threads for faster scanning.
- Simple command-line interface.
- Supports both IPv4 and IPv6 addresses.

### Usage

Build the project with Cargo:

```sh
cargo build --release
```

Run the scanner with one of the following commands:

- Show help message:
  ```
  ip_sniffer.exe -h
  ```

- Scan an IP address with the default 4 threads:
  ```
  ip_sniffer.exe 192.168.1.1
  ```

- Scan an IP address with a custom number of threads (e.g., 100):
  ```
  ip_sniffer.exe -j 100 192.168.1.1
  ```

### Output

The program prints a dot (.) for each open port found and then lists all open ports at the end.

---

You can add this to your README or project documentation!
