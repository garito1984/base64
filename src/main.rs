mod config;
mod encoder;

use std::fs;
use std::io;

const BASE64_ENCODING_INCREASE: f64 = 1.36;

//
// Based on RFC 4648: The Base16, Base32, and Base64 Data Encodings
//
// Here https://datatracker.ietf.org/doc/html/rfc4648
//
//
// Test with command:
// echo -n "g" | ./main | base64 -d
//
fn main() -> Result<(), io::Error> {
    let (width, is_url, filename) = match config::args() {
        Ok(args) => args,
        Err(msg) => {
            println!("Bad arguments: {msg}");
            std::process::exit(1);
        }
    };

    let mut input: Box<dyn io::Read> = match filename {
        Some(filename) => Box::new(io::BufReader::new(fs::File::open(filename)?)),
        None => Box::new(io::BufReader::new(io::stdin())),
    };

    let mut buf = encoder::Buffer::new(width, is_url);
    let mut base64: Vec<u8> =
        Vec::with_capacity((buf.get_buf_len() as f64 * BASE64_ENCODING_INCREASE) as usize);

    while buf.read(&mut input)? > 0 {
        // Process
        buf.encode(&mut base64);

        // Print the encoded version
        buf.print(&base64);

        // Clear for next iteration
        base64.clear();
    }

    Ok(())
}
