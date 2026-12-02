// use rodio::{Decoder, OutputStreamBuilder, Sink, Source};
// use std::io::Cursor;

// static TROLL_MUSIC: &[u8] = include_bytes!("../../assets/music.mp3");

// pub fn play_troll_sound() {
//     std::thread::spawn(|| {
//         let Ok(stream) = OutputStreamBuilder::open_default_stream() else {
//             return;
//         };

//         let sink = Sink::connect_new(stream.mixer());
//         let cursor = Cursor::new(TROLL_MUSIC);
//         let Ok(source) = Decoder::new(cursor) else {
//             return;
//         };

//         sink.append(source.repeat_infinite());
//         sink.sleep_until_end();
//     });
// }