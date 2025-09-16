
use std::{fs::OpenOptions, io::{BufRead, BufReader, Read}};

use chacha20::{
    cipher::{
        KeyIvInit,
        StreamCipher,
        StreamCipherSeek
    },
    ChaCha20
};

fn main() {

    let file = OpenOptions::new()
        .read(true)
        .open("./src/src.txt")
        .expect("Error load file");

    let mut buf = BufReader::new(file);
    let mut bytes: Vec<u8> = vec![];
    buf.read_to_end(&mut bytes).expect("Error read text from file");

    let key = [0x42; 32];
    let nonce = [0x24; 12];

    let mut cipher = ChaCha20::new(&key.into(), &nonce.into());
    cipher.apply_keystream(&mut bytes);

    use std::io::Write;
    let mut out_file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open("./src/dst.txt")
        .expect("Error open dst.txt for writing");

    out_file.write_all(&bytes).expect("Error write encrypted data");

    let dec_file = OpenOptions::new()
        .read(true)
        .open("./src/dst.txt")
        .expect("Error open dst.txt for reading");

    let mut dec_buf = BufReader::new(dec_file);
    let mut dec_bytes: Vec<u8> = vec![];
    dec_buf.read_to_end(&mut dec_bytes).expect("Error read encrypted file");

    let mut decrypt_cipher = ChaCha20::new(&key.into(), &nonce.into());
    decrypt_cipher.apply_keystream(&mut dec_bytes);

    println!("Расшифровка: {}", String::from_utf8_lossy(&dec_bytes));
}
