mod command;
mod slip;

use crate::command::CommandPacket;
use clap::Parser;
use std::{
    io::{BufRead, BufReader},
    time::Duration,
};

fn hex_dump(data: &[u8]) {
    for chunk16 in data.chunks(16) {
        for chunk8 in chunk16.chunks(8) {
            for &byte in chunk8 {
                print!("{:02X}", byte);
            }
            print!(" ");
        }
        let diff = 16 - chunk16.len();

        for _ in 0..diff {
            print!("  ");
        }
        for _ in 0..(diff + 1) / 8 {
            print!(" ");
        }

        print!("| ");
        for &byte in chunk16 {
            if byte.is_ascii_graphic() || byte == b' ' {
                print!("{}", byte as char);
            } else {
                print!(".");
            }
        }
        println!();
    }
}

#[derive(Debug, Parser)]
struct Args {
    /// Port to use
    #[arg(short, long)]
    port: Option<String>,

    /// Enter monitor mode
    #[arg(short, long)]
    monitor: bool,
}

pub struct SerialSlipDecoder {
    state: slip::State,
    buffer: Vec<u8>,
    slip_ready: bool,
}
impl SerialSlipDecoder {
    pub fn new() -> Self {
        Self {
            state: slip::State::default(),
            buffer: Vec::new(),
            slip_ready: false,
        }
    }
    pub fn read(&mut self, mut reader: impl BufRead) -> std::io::Result<usize> {
        if self.slip_ready {
            return Ok(0);
        }

        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            return Ok(0);
        }

        let mut p = 0;
        // if new packet, skip to first END
        if self.buffer.is_empty() {
            let Some(f) = buf.iter().position(|&b| b == slip::END) else {
                let len = buf.len();
                reader.consume(len);
                return Ok(len);
            };
            if f == buf.len() - 1 {
                let len = buf.len();
                reader.consume(len);
                return Ok(len);
            }
            p = f + 1;
        }

        let (consumed, ended) = slip::decode(&buf[p..], &mut self.buffer, &mut self.state)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        reader.consume(consumed + p);

        if ended {
            self.slip_ready = true;
        }

        Ok(consumed + p)
    }

    pub fn take_slip(&mut self) -> Option<Vec<u8>> {
        if self.slip_ready {
            self.slip_ready = false;
            let mut buf = Vec::new();
            std::mem::swap(&mut buf, &mut self.buffer);
            Some(buf)
        } else {
            None
        }
    }
}

fn main() {
    let args = Args::parse();

    let mut port = serialport::new(
        args.port.unwrap_or_else(|| {
            serialport::available_ports()
                .unwrap()
                .into_iter()
                .next()
                .unwrap()
                .port_name
        }),
        115_200,
    )
    .timeout(Duration::from_millis(100))
    .open()
    .unwrap();

    match port.name() {
        Some(name) => println!("Opened port: {}", name),
        None => println!("Opened port"),
    }

    if args.monitor {
        println!("Entering monitor mode");
        monitor(port.as_mut()).unwrap();
    } else {
        sync(&mut BufReader::new(port));
    }
}

fn sync(port: &mut BufReader<Box<dyn serialport::SerialPort>>) {
    let mut decoder = SerialSlipDecoder::new();

    let mut bytes = vec![];
    CommandPacket::SYNC.write(&mut bytes).unwrap();

    let mut slip = vec![slip::END];
    slip::encode(&bytes, &mut slip);
    slip.push(slip::END);

    loop {
        println!("Written:");
        hex_dump(&bytes);
        port.get_mut().write_all(&slip).unwrap();
        port.get_mut().flush().unwrap();

        match decoder.read(&mut *port) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
            Err(e) => panic!("Error reading from port: {}", e),
        }
        if let Some(msg) = decoder.take_slip() {
            println!("Read:");
            hex_dump(&msg);

            if &msg
                == &[
                    0x01, 0x08, 0x04, 0x00, 0x07, 0x07, 0x12, 0x20, 0x00, 0x00, 0x00, 0x00,
                ]
            {
                println!("Got SYNC response");
                break;
            }
        }
    }
}

fn monitor(port: &mut dyn serialport::SerialPort) -> std::io::Result<()> {
    loop {
        let bytes = port.bytes_to_read()?;
        if bytes != 0 {
            let mut buf = [0; 256];
            port.read(&mut buf)?;
            print!("{}", String::from_utf8_lossy(&buf));
        }
    }
}
