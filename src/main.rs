use std::fs;
use std::path::PathBuf;

/// Supported audio formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AudioFormat {
    Mp3,
    Wav,
    Flac,
    Aac,
    Ogg,
    M4a,
    Wma,
    Alac,
    Aiff,
    Dsd,
    Opus,
}

impl AudioFormat {
    fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "mp3" => Some(AudioFormat::Mp3),
            "wav" => Some(AudioFormat::Wav),
            "flac" => Some(AudioFormat::Flac),
            "aac" => Some(AudioFormat::Aac),
            "ogg" => Some(AudioFormat::Ogg),
            "m4a" => Some(AudioFormat::M4a),
            "wma" => Some(AudioFormat::Wma),
            "alac" => Some(AudioFormat::Alac),
            "aiff" => Some(AudioFormat::Aiff),
            "dsd" => Some(AudioFormat::Dsd),
            "opus" => Some(AudioFormat::Opus),
            _ => None,
        }
    }
}

fn scan_audio_files(folder_path: &str) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut audio_files = Vec::new();
    scan_directory(folder_path, &mut audio_files)?;
    Ok(audio_files)
}

fn scan_directory(path: &str, results: &mut Vec<PathBuf>) -> Result<(), std::io::Error> {
    let entries = fs::read_dir(path)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            scan_directory(path.to_str().unwrap(), results)?;
        } else if path.is_file() {
            if let Some(extension) = path.extension() {
                if let Some(ext_str) = extension.to_str() {
                    if AudioFormat::from_extension(ext_str).is_some() {
                        results.push(path);
                    }
                }
            }
        }
    }
    Ok(())
}

fn lookup_audio() {
    match scan_audio_files("./audio") {
        Ok(audio_files) => {
            println!("Found {} audio files:", audio_files.len());
            for file in audio_files {
                println!("  - {}", file.display());
            }
        }
        Err(e) => println!("Error scanning audio folder: {}", e),
    }
}

fn main() {
    println!("RustAMP");
    lookup_audio();
}
