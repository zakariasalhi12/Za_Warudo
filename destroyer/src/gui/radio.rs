use rodio::{Decoder, OutputStreamBuilder, Sink};
use std::io::Cursor;

static ZA_WARUDO: &[u8] = include_bytes!("../../assets/za-warudo.mp3");
static ZERO: &[u8] = include_bytes!("../../assets/zero.mp3");

pub fn play_zero() {
    std::thread::spawn(|| {
        let Ok(stream) = OutputStreamBuilder::open_default_stream() else {
            return;
        };

        let sink = Sink::connect_new(stream.mixer());
        let cursor = Cursor::new(ZERO);

        let Ok(source) = Decoder::new(cursor) else {
            return;
        };

        sink.append(source);
        sink.sleep_until_end();
    });
}

pub fn play_za_warudo() {
    std::thread::spawn(|| {
        let Ok(stream) = OutputStreamBuilder::open_default_stream() else {
            return;
        };

        let sink = Sink::connect_new(stream.mixer());
        let cursor = Cursor::new(ZA_WARUDO);

        let Ok(source) = Decoder::new(cursor) else {
            return;
        };

        sink.append(source);
        sink.sleep_until_end();
    });
}