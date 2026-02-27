use std::{
    io::{BufWriter,Write},
    fs::File,
};

use rand::random_range;

struct WaveFileHeader
{
   
    // the "riff" chunk descriptor
    chunk_id : [u8; 4],
    chunk_size: u32,
    format: [u8; 4],

    // the "fmt" sub-chunk
    sub_chunk_1_id: [u8; 4],
    sub_chunk_1_size: u32,
    audio_format: u16,
    num_channels: u16,
    sample_rate: u32,
    byte_rate: u32,
    block_align: u16,
    bits_per_sample: u16,

    // the "data" sub chunk,
    sub_chunk_2_id: [u8;4], 
    sub_chunk_2_size: u32,

}

struct AudioEngine
{
    duration: u32,
    rate: u32,
    frame_count: u32,
    length: u32,
    wav_file_header: WaveFileHeader,
    
    // the sample data
    samples: Vec<[f32;2]>,
}


impl AudioEngine {
    fn new(duration: u32,rate: u32) -> Self {
        let chan_num: u16  = 2; // number of channels the audio file will have
        let frame_count: u32 = duration * rate;
        let bits: u32 = 16; // how do i explain this..
        let audio_format: u16 = 1; // 1 == PCM
        let length: u32 = (frame_count * chan_num as u32 * bits) / 8; // 8 is a magic number..
           


        Self {
            duration: duration,
            rate: rate,
            frame_count: frame_count,
            length: length,
            samples: Vec::new(),

            wav_file_header: WaveFileHeader {
                chunk_id:*b"RIFF",
                chunk_size: length + 44 - 8,
                format: *b"WAVE",

                sub_chunk_1_id: *b"fmt ",
                sub_chunk_1_size: bits,
                audio_format: audio_format,
                num_channels: 2 as u16,
                sample_rate: rate,
                byte_rate: (rate * bits * chan_num as u32) / 8, 
                block_align: (chan_num as u16 * bits as u16) / 8,
                bits_per_sample: bits as u16,

                
                sub_chunk_2_id: *b"data",
                sub_chunk_2_size: length,
            }
        }
    }

    fn render(&mut self, file_name: &str) -> std::io::Result<()>
    {
        let file = File::create(file_name)?;
        let mut writer = BufWriter::new(file);

        // writing each and every element of the struct into the file
        writer.write_all(&self.wav_file_header.chunk_id)?;
        writer.write_all(&self.wav_file_header.chunk_size.to_le_bytes())?;
        writer.write_all(&self.wav_file_header.format)?;

        writer.write_all(&self.wav_file_header.sub_chunk_1_id)?;
        writer.write_all(&self.wav_file_header.sub_chunk_1_size.to_le_bytes())?;
        writer.write_all(&self.wav_file_header.audio_format.to_le_bytes())?;
        writer.write_all(&self.wav_file_header.num_channels.to_le_bytes())?;
        writer.write_all(&self.wav_file_header.sample_rate.to_le_bytes())?;
        writer.write_all(&self.wav_file_header.byte_rate.to_le_bytes())?;
        writer.write_all(&self.wav_file_header.block_align.to_le_bytes())?;
        writer.write_all(&self.wav_file_header.bits_per_sample.to_le_bytes())?;
        
        writer.write_all(&self.wav_file_header.sub_chunk_2_id)?;
        writer.write_all(&self.wav_file_header.sub_chunk_2_size.to_le_bytes())?;

        // writing the samples in the file        
        for i in 0..self.samples.len()
        {
            let [left , right] = self.samples[i];

            writer.write_all(&left.to_le_bytes())?;
            writer.write_all(&right.to_le_bytes())?;
        }

        Ok(())
    }

    fn start(&mut self)
    {
        let channel_1 = vec![0.0f32; self.frame_count as usize];
        let channel_2 = vec![0.0f32; self.frame_count as usize];

        for i in 0..self.frame_count as usize
        {
            self.samples.push([channel_1[i], channel_2[i]]);
        }       
    }

    fn add_sine_wav(&mut self, freq: f32)
    {
        let sample_rate = self.rate;
        for (i , pair) in self.samples.iter_mut().enumerate()
        {
            let t = i as f32 / sample_rate as f32;
            let sample = ( t * freq * 2.0 * std::f32::consts::PI).sin();

            pair[0] += sample;
            pair[1] += sample;
        }
    }

    fn add_noise(&mut self, amplitude: f32)
    {
        for pair in self.samples.iter_mut()
        {
            let noise_l = (random_range(-0.5..0.5) * 2.0 * 1.0) * amplitude;
            let noise_r = (random_range(-0.5..0.5) * 2.0 * 1.0) * amplitude;

            pair[0] += noise_l;
            pair[1] += noise_r;
        }
    }
}

fn main() {
    let duration: u32 = 10;
    let rate: u32 = 96000;
    let mut audio_engine = AudioEngine::new(duration, rate);    

    audio_engine.start();
    audio_engine.add_sine_wav(440.0);
 //   audio_engine.add_noise(0.1);
    
    audio_engine.render("sine_with_noise.wav");
}
