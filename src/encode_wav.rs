use std::{
    f64::consts::TAU,
    io::{Seek, SeekFrom, Write},
};
const SAMPLE_RATE: u32 = 44_100;
const BYTE_RATE: u32 = SAMPLE_RATE * 2;

struct Oscillator {
    frequency: f64,
    amplitude: f64,
    angle: f64,
}

impl Default for Oscillator {
    fn default() -> Self {
        Oscillator {
            frequency: 440.0,
            amplitude: 0.8,
            angle: 0.0,
        }
    }
}

impl Oscillator {
    fn next_sample(&mut self) -> f64 {
        let sample = self.amplitude * self.angle.sin();
        let offset = TAU * self.frequency / SAMPLE_RATE as f64;
        self.angle = (self.angle + offset) % TAU;
        sample
    }
}

fn linear_quant(sample: f64) -> i16 {
    // bit depth = 16 bits
    // (sample.clamp(-1.0, 1.0) * f64::from(i16::MAX)).round() as i16
    let x_min = -1.0;
    let x_max = 1.0;
    let q_min = f64::from(i16::MIN);
    let q_max = f64::from(i16::MAX);
    let scale = (x_max - x_min) / (q_max - q_min);
    let zero_point = (q_min - x_min / scale).round();
    let q = (sample.clamp(x_min, x_max) / scale).round() + zero_point;
    q as i16
}

pub fn encode() -> std::io::Result<()> {
    std::fs::create_dir_all("./data")?;
    let file = std::fs::File::create("./data/waveform.wav")?;
    let mut writer = std::io::BufWriter::new(file);

    let mut sine_wave = Oscillator::default();
    writer.write_all(b"RIFF")?;
    writer.write_all(&[0_u8; 4])?; // byte index 4
    writer.write_all(b"WAVE")?;
    writer.write_all(b"fmt ")?;
    writer.write_all(&16_u32.to_le_bytes())?;
    writer.write_all(&1_u16.to_le_bytes())?;
    writer.write_all(&1_u16.to_le_bytes())?;
    writer.write_all(&SAMPLE_RATE.to_le_bytes())?;
    writer.write_all(&BYTE_RATE.to_le_bytes())?;
    writer.write_all(&2_u16.to_le_bytes())?;
    writer.write_all(&16_u16.to_le_bytes())?;
    writer.write_all(b"data")?;
    writer.write_all(&[0_u8; 4])?; // byte index 28
    for _ in 0..SAMPLE_RATE {
        let sample = sine_wave.next_sample();
        let quant_sample = linear_quant(sample);
        writer.write_all(&quant_sample.to_le_bytes())?;
    }
    let size_in_bytes = writer.stream_position()?; // writer.seek(SeekFrom::Current(0))
    writer.seek(SeekFrom::Start(4))?;
    let new_bytes = (size_in_bytes - 8) as u32;
    writer.write_all(&new_bytes.to_le_bytes())?;
    writer.seek(SeekFrom::Start(28))?;
    let subchunk2_size = (size_in_bytes - 32) as u32;
    writer.write_all(&subchunk2_size.to_le_bytes())?;
    writer.flush()?;
    Ok(())
}
