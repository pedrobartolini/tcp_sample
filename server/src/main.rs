use std::io::Read;
use std::net::TcpStream;

use bytes::Buf;

fn main() -> anyhow::Result<()> {
  let server = std::net::TcpListener::bind(("0.0.0.0", 1234))?;

  loop {
    if let Ok((stream, addr)) = server.accept() {
      // feel free to do something with the reader
      let Ok(writer) = stream.try_clone() else { continue };

      // spawn reader task
      std::thread::spawn(|| _ = handle_stream(stream));
    }
  }
}

fn handle_stream(mut reader: TcpStream) -> anyhow::Result<()> {
  let mut queue = bytes::BytesMut::new();
  let mut buffer = [0u8; 4096];

  loop {
    // reads the stream (blocks until it reads or errors)
    let readen_bytes = reader.read(&mut buffer)?;

    // readen_bytes = 0 means EOF (other half closed)
    if readen_bytes == 0 {
      return Err(anyhow::anyhow!("connection closed graciously"));
    }

    // push bytes into queue
    queue.extend_from_slice(&buffer[..readen_bytes]);

    while let Some(message) = try_collect_packet(&mut queue) {
      // treat your message

      println!("message received: {message:?}");

      match message {
        Message::Attack => {}
        _ => ()
      }
    }
  }
}

// tcp is an ordered byte stream, so its fine we always expect this frame from client: [LEN, ...PACKET]
fn try_collect_packet(queue: &mut bytes::BytesMut) -> Option<Message> {
  // check if we have atleast the expected packet_len bytes
  if queue.len() < 2 {
    return None
  }

  // expected packet len
  let packet_len = u16::from_ne_bytes([queue[0], queue[1]]) as usize;

  // check if we have the packet
  if queue.len() < 2 + packet_len {
    return None;
  }

  // packet bytes that represent the message
  let packet_slice = &queue[2..packet_len + 2];

  // deserialize the message bytes
  // if this fails, it means mostly client is sending unsupported messages
  let (message, _) = match bincode::serde::decode_from_slice(packet_slice, bincode::config::standard()) {
    Ok(m) => m,
    Err(err) => {
      eprintln!("{err}");
      // lets advance, anyway
      queue.advance(packet_len + 2);
      return None;
    }
  };

  queue.advance(packet_len + 2);

  Some(message)
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum Message {
  HelloWorld,
  Pos(usize, usize),
  Attack
}
