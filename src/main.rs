mod decode_wav;
mod encode_wav;

fn main() {
    match encode_wav::encode() {
        Ok(()) => println!("Created ./data/waveform.wav"),
        Err(err) => eprintln!("Failed to encode WAV file: {err}"),
    }
    // match decode::decode_wav("./data/sine-440hz-1s--18dbfs.wav") {
    //     Ok(_) => (),
    //     Err(e) => eprintln!("{e}"),
    // };
}
