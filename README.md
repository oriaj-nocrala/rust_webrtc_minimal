# 🚀 Minimal WebRTC Server in Rust

A minimal WebRTC signaling server implementation in Rust using Actix-Web and WebSockets.

## ✨ Features

- **WebSocket Support**: Real-time communication for WebRTC signaling
- **Room Management**: Create and manage WebRTC rooms
- **CORS Enabled**: Ready for cross-origin requests
- **Health Check**: Simple endpoint to verify server status
- **Minimal Dependencies**: Clean and lightweight implementation

## 🛠️ Technologies Used

- **[Actix-Web](https://actix.rs/)** - Fast and powerful web framework
- **[Actix-WS](https://docs.rs/actix-ws/)** - WebSocket support
- **[Tokio](https://tokio.rs/)** - Async runtime
- **[Serde](https://serde.rs/)** - Serialization framework
- **[UUID](https://docs.rs/uuid/)** - Unique identifier generation

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+ installed
- Cargo package manager

### Installation & Running

1. Clone the repository:
```bash
git clone https://github.com/oriaj-nocrala/rust_webrtc_minimal.git
cd rust_webrtc_minimal
```

2. Run the server:
```bash
cargo run
```

The server will start on `http://127.0.0.1:8080`

## 📡 API Endpoints

### Health Check
- **GET** `/health` - Returns server status

### WebSocket Connection
- **GET** `/ws` - WebSocket endpoint for WebRTC signaling

## 🏗️ Project Structure

```
src/
├── main.rs          # Server setup and configuration
├── handlers.rs      # HTTP and WebSocket handlers
├── models.rs        # Data structures and message types
└── room_manager.rs  # Room management logic
```

## 🔧 Development

### Building
```bash
cargo build
```

### Running in Development
```bash
cargo run
```

### Building for Release
```bash
cargo build --release
```

## 📝 Usage Example

Connect to the WebSocket endpoint to start signaling:

```javascript
const ws = new WebSocket('ws://127.0.0.1:8080/ws');

ws.onopen = () => {
    console.log('Connected to WebRTC signaling server');
};

ws.onmessage = (event) => {
    const message = JSON.parse(event.data);
    console.log('Received:', message);
};
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## 📄 License

This project is open source and available under the [MIT License](LICENSE).

---

**Made with ❤️ and Rust**