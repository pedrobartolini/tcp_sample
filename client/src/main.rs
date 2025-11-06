use std::io::Read;
use std::io::Write;
use std::net::TcpStream;

use bytes::Buf;

fn main() -> anyhow::Result<()> {
  let mut stream = TcpStream::connect(("127.0.0.1", 1234))?;

  // Example: send some messages
  send_message(&mut stream, Message::HelloWorld)?;
  send_message(&mut stream, Message::Pos(10, 20))?;
  send_message(&mut stream, Message::Attack)?;

  // Clone stream for reading
  let reader = stream.try_clone()?;

  // Spawn reader task to handle incoming messages
  std::thread::spawn(|| _ = handle_stream(reader));

  // Keep the main thread alive (or send more messages)
  loop {
    std::thread::sleep(std::time::Duration::from_secs(1));
    // You can send more messages here
    // send_message(&mut stream, Message::Attack)?;
  }
}

fn send_message(stream: &mut TcpStream, message: Message) -> anyhow::Result<()> {
  // Serialize the message
  let packet_bytes = bincode::serde::encode_to_vec(&message, bincode::config::standard())?;
  let packet_len = packet_bytes.len() as u16;

  // Create frame: [LEN, ...PACKET]
  let len_bytes = packet_len.to_ne_bytes();

  // Write length prefix
  stream.write_all(&len_bytes)?;
  // Write packet data
  stream.write_all(&packet_bytes)?;
  stream.flush()?;

  Ok(())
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

    if let Some(message) = try_collect_packet(&mut queue) {
      // treat your message
      match message {
        Message::HelloWorld => println!("Received: HelloWorld"),
        Message::Pos(x, y) => println!("Received: Pos({}, {})", x, y),
        Message::Attack => println!("Received: Attack")
      }
    }
  }
}

// tcp is an ordered byte stream, so its fine we always expect this frame from server: [LEN, ...PACKET]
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
  // if this fails, it means mostly server is sending unsupported messages
  let (message, _) = match bincode::serde::decode_from_slice(packet_slice, bincode::config::standard()) {
    Ok(m) => m,
    Err(err) => {
      eprintln!("{err}");
      // lets advance, anyway
      queue.advance(packet_len + 2);
      return None;
    }
  };

  // advance the queue
  queue.advance(packet_len + 2);

  Some(message)
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum Message {
  HelloWorld,
  Pos(usize, usize),
  Attack
}
