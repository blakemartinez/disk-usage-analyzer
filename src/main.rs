use clap::{Command, Arg};
fn main() {
    let matches = Command::new("file_analyzer")
    .arg(Arg::new("path").long("path").short('p').required(true)).get_matches();
    
    let path = matches.get_one::<String>("path").unwrap();
    println!("path: {:?}", path);
}
