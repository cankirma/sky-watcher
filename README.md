# Sky Watcher

Real-time flight tracking application using Rust (Ingestor), Go (Broadcaster), Redis (Streams), and React (Frontend).

![Sky Watcher Demo](assets/demo_screenshot.png)

## Architecture

- **Ingestor (Rust)**: Fetches flight data from OpenSky Network API and pushes to Redis Stream (`XADD`).
- **Redis**: Message broker and temporary storage.
- **Broadcaster (Go)**: Consumes data from Redis Stream (`XREAD`) and broadcasts to connected WebSocket clients.
- **Web Client (React)**: Visualizes flight data on a **Leaflet** (OpenStreetMap) map.

## Prerequisites

- Docker & Docker Compose
- Node.js & npm (for local frontend dev)
- Go 1.22+ (for local backend dev)
- Rust (for local ingestor dev)

## Getting Started

### 1. Configuration

Create `.env` files from examples:

```bash
cp ingestor/.env.example ingestor/.env
cp broadcaster/.env.example broadcaster/.env
cp webclient/.env.example webclient/.env
```



### 2. Run with Docker Compose

```bash
docker-compose up --build
```

Access the application at `http://localhost:5173`.

### 3. Local Development

**Redis**:
```bash
docker run -p 6379:6379 redis:alpine
```

**Ingestor**:
```bash
cd ingestor
cargo run
```

**Broadcaster**:
```bash
cd broadcaster
go mod tidy
go run .
```

**Web Client**:
```bash
cd webclient
npm install
npm run dev
```

## Data Model

Standardized `FlightData` schema:
- `icao24`: Unique ICAO 24-bit address
- `latitude`, `longitude`, `velocity`, `true_track`, `on_ground`, `geo_altitude`, `last_contact`.
