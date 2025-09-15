use std::io::{self, Write};
use std::env;
use std::net::{IpAddr, TcpStream};
use std::str::FromStr;
use std::process;
use std::sync::mpsc::{Sender, channel};
use std::thread;
//Create a struct to hold all arguments
const MAX: u16 = 65535;
struct Arguments {
    flag: String,
    ipaddr: IpAddr,
    threads: u16,
}

//impl methods for the struct
impl Arguments{
    fn new(args: &[String] ) -> Result<Arguments, &'static str>{
        if args.len() < 2{
            return Err("not enough arguments");
        } else if args.len() > 4 {
            return Err("Too many arguments")
        }
        let f =  args[1].clone();
        if let Ok(ipaddr) = IpAddr::from_str(&f){
            return Ok(Arguments {flag: String::from(""), ipaddr, threads:4});
        } else{
            let flag = args[1].clone();
            if (flag.contains("-h") || flag.contains("-help")) && args.len() == 2 {
                println!("Usage: -j <threads> <ipaddress> to select how many threads you want\r\n-h or -help to show this help message");
                return Err("help");
            } else if flag.contains("-h") || flag.contains("-help") {
                return Err("Too many Arguments");
            } else if flag.contains("-j") {
                if args.len() != 4 {
                    return Err("Invalid number of arguments for -j");
                }
                let threads = match args[2].parse::<u16>() {
                    Ok(s) => s,
                    Err(_) => return Err("Failed to parse thread number")
                };
                let ipaddr = match IpAddr::from_str(&args[3]) {
                    Ok(s) => s,
                    Err(_) => return Err("Not a valid IP address, must be an IPV4 OR IPV6")
                };
                return Ok(Arguments{threads, flag, ipaddr});
            } else {
                return Err("Invalid Syntax");
            }
        }
    }

}

fn scan(tx: Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16 ){
    let mut port: u16 = start_port + 1;
    loop {
        if port > MAX {
            break;
        }
        match TcpStream::connect((addr, port)) {
            Ok(_) => {
                print!(".");
                io::stdout().flush().unwrap();
                tx.send(port).unwrap();
            }
            Err(_) => {}
        }
        port += num_threads;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect(); //This takes all argumenst passed to the command line.
    let program = args[0].clone();
    let arguments = Arguments::new(&args).unwrap_or_else(
        |err| {
            if err.contains("help"){
                process::exit(0);
            } else {
                eprintln!("Problem parsing arguments: {}: {}", program, err);
                process::exit(0);
            }
        }
    );
    let num_threads = arguments.threads;
    let (tx, rx) = channel();
    let addr = arguments.ipaddr;
    for i in 0..num_threads {
        let tx = tx.clone();
        let addr = addr.clone();
        thread::spawn(move || {
            scan(tx, i, addr, num_threads);
        });
    }
    let mut out = vec![];
    drop(tx);
    for p in rx{
        out.push(p);
    }
    println!("");
    out.sort();
    for v in out{
        println!("{} is open", v);
    }
}
//Valid inputs for the CLI tool
//ip_sniffer.exe -h
//ip_sniffer.exe -j 100 192.168.1.1
//ip_sniffer.exe 192.168.1.1
