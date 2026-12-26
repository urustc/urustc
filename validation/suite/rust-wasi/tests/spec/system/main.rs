//! What `std` asks of the host: a folder that the program was given, streams, clocks, random
//! numbers, and an answer to what a WASI program cannot do.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

fn files() -> io::Result<()> {
    let folder = Path::new("notes");
    fs::create_dir(folder)?;
    println!("{:?}", fs::create_dir(folder).map_err(|error| error.kind()));
    let path = folder.join("one.txt");
    let mut file = File::create(&path)?;
    writeln!(file, "first line")?;
    file.write_all(b"second line\n")?;
    drop(file);
    OpenOptions::new().append(true).open(&path)?.write_all("dritte Zeile é\n".as_bytes())?;
    let lines: Vec<String> = BufReader::new(File::open(&path)?).lines().collect::<Result<_, _>>()?;
    println!("{lines:?}");
    let mut file = File::open(&path)?;
    println!("{}", file.seek(SeekFrom::End(-7))?);
    let mut end = String::new();
    file.read_to_string(&mut end)?;
    println!("{end:?} {}", file.metadata()?.len());
    fs::rename(&path, folder.join("two.txt"))?;
    fs::copy(folder.join("two.txt"), folder.join("three.txt"))?;
    let names: BTreeMap<String, u64> = fs::read_dir(folder)?
        .map(|entry| {
            let entry = entry?;
            Ok((entry.file_name().into_string().unwrap(), entry.metadata()?.len()))
        })
        .collect::<io::Result<_>>()?;
    println!("{names:?} {}", path.exists());
    fs::remove_dir_all(folder)?;
    println!("{:?}", fs::read(folder).map_err(|error| error.kind()));
    // Only the folders that the host names exist.
    println!("{:?}", File::open("/etc/hostname").is_err());
    Ok(())
}

fn main() {
    files().unwrap();
    println!("{} {:?}", std::env::args().len(), std::env::var("NOTHING"));
    let start = Instant::now();
    std::thread::sleep(Duration::from_millis(3));
    println!("{}", start.elapsed() >= Duration::from_millis(3));
    println!("{}", SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs() > 1 << 30);
    let seeds: Vec<_> = (0..2).map(|_| std::hash::RandomState::new()).collect();
    println!("{}", seeds.len());
    let mut text = String::new();
    println!("{:?} {text:?}", io::stdin().read_to_string(&mut text));
    io::stderr().write_all(b"").unwrap();

    let unsupported = |error: io::Error| error.kind() == ErrorKind::Unsupported;
    println!("{:?}", std::thread::Builder::new().spawn(|| 1).map(|_| ()).map_err(unsupported));
    println!("{:?}", std::process::Command::new("true").spawn().map(|_| ()).map_err(unsupported));
    println!("{:?}", std::net::TcpStream::connect("127.0.0.1:1").map(|_| ()).map_err(unsupported));
    println!("{:?}", std::thread::available_parallelism().map_err(unsupported));
    print!("the end, without a newline");
}
