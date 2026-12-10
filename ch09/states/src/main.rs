#[derive(Debug)]
enum Connection {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session: String },
}

impl Connection {
    fn step(self, server_ok: bool) -> Connection {
        match self {
            Connection::Disconnected => Connection::Connecting { attempt: 1 },
            Connection::Connecting { attempt } if server_ok => Connection::Connected {
                session: format!("session-{attempt}"),
            },
            Connection::Connecting { attempt } if attempt < 3 => Connection::Connecting {
                attempt: attempt + 1,
            },
            Connection::Connecting { .. } => Connection::Disconnected,
            Connection::Connected { session } => Connection::Connected { session },
        }
    }

    fn session(&self) -> Option<&str> {
        match self {
            Connection::Connected { session } => Some(session),
            _ => None,
        }
    }
}

fn main() {
    let mut connection = Connection::Disconnected;
    for server_ok in [false, false, true, true] {
        connection = connection.step(server_ok);
        println!("{connection:?}");
    }
    println!("session: {:?}", connection.session());

    let mut unlucky = Connection::Disconnected;
    for _ in 0..5 {
        unlucky = unlucky.step(false);
    }
    println!("{unlucky:?}, session {:?}", unlucky.session());
}
