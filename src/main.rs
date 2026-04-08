use std::{
    env,
    io::{self, Write},
    net::{IpAddr, TcpStream},
    process,
    str::FromStr,
    sync::mpsc::{self, Sender},
    thread,
};

struct Arguments {
    threads: u16,
    ip_addr: IpAddr,
}

impl Arguments {
    fn new(args: &Vec<String>) -> Result<Arguments, &'static str> {
        if args.len() < 2 {
            return Err("not enought arguments");
        } else if args.len() > 4 {
            return Err("too many arguments");
        }

        if args[1].contains("-h") || args[1].contains("-help") {
            if args.len() == 2 {
                println!(
                    "Usage: -n to configure the number of threads.\r\n -help or -h to display this help message"
                );
                return Err("help");
            } else {
                return Err("too many arguments");
            }
        }

        let mut num_threads: u16 = 1;
        if args[1].contains("-n") {
            if args.len() == 2 {
                return Err("not enough arguments");
            } else {
                if args.len() < 4 {
                    return Err("not enough arguments");
                } else {
                    num_threads = args[2].parse::<u16>().expect("Error parsing thread count");
                }
            }
        }

        let ip_val = &args[args.len() - 1];

        if let Ok(ipaddr) = IpAddr::from_str(ip_val) {
            return Ok(Arguments {
                threads: num_threads,
                ip_addr: ipaddr,
            });
        }

        return Err("Unknown error");
    }
}

const MAX: u16 = 65535;

fn scan(ip_addr: &IpAddr, port: u16, tx: Sender<u16>, max_port: u16) {
    for port_num in port..=max_port {
        match TcpStream::connect((ip_addr.to_string(), port_num)) {
            Ok(_conn) => {
                print!(".");
                io::stdout().flush().unwrap();
                tx.send(port).unwrap();
            }
            Err(_err) => {}
        }
    }
}

fn run(program: Arguments) {
    let mut available_ports: Vec<u32> = vec![];
    let (tx, rx) = mpsc::channel::<u16>();
    let chunk_size = MAX / program.threads;
    let mut handles = vec![];

    for n in 1..=program.threads {
        let tx_clone = tx.clone();
        let chunk_start = (n - 1) * (chunk_size) + 1;
        let mut chunk_stop = chunk_start - 1 + chunk_size;

        if n == program.threads {
            chunk_stop = MAX;
        }

        let handle =
            thread::spawn(move || scan(&program.ip_addr, chunk_start, tx_clone, chunk_stop));

        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }

    drop(tx);

    for port_rc in rx {
        available_ports.push(port_rc.into());
    }

    println!("");
    for port in available_ports {
        println!("{:?} PORT is available", port);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match Arguments::new(&args) {
        Ok(prog) => run(prog),
        Err(err) => {
            if err == "help" {
                return;
            }

            println!("{}", err);
            process::exit(0);
        }
    }
}
