package main

import (
	"context"
	"encoding/json"
	"log"
	"os"
	"time"

	"github.com/gofiber/contrib/websocket"
	"github.com/gofiber/fiber/v2"
	"github.com/gofiber/fiber/v2/middleware/cors"
	"github.com/redis/go-redis/v9"
)

var ctx = context.Background()

// FlightData matches the shared JSON schema
type FlightData struct {
	Icao24        string   `json:"icao24"`
	Callsign      *string  `json:"callsign"`
	OriginCountry string   `json:"origin_country"`
	Longitude     float64  `json:"longitude"`
	Latitude      float64  `json:"latitude"`
	Velocity      float64  `json:"velocity"`
	TrueTrack     float64  `json:"true_track"`
	OnGround      bool     `json:"on_ground"`
	GeoAltitude   *float64 `json:"geo_altitude"`
	LastContact   int64    `json:"last_contact"`
}

func main() {
	app := fiber.New()

	// Load Configuration
	redisURL := getEnv("REDIS_URL", "redis://localhost:6379")
	streamKey := getEnv("REDIS_STREAM_KEY", "flight_data")
	port := getEnv("PORT", "3000")
	allowedOrigins := getEnv("ALLOWED_ORIGINS", "http://localhost:5173")

	// Middleware: CORS
	app.Use(cors.New(cors.Config{
		AllowOrigins: allowedOrigins,
		AllowHeaders: "Origin, Content-Type, Accept",
	}))

	// Initialize Redis Client
	opt, err := redis.ParseURL(redisURL)
	if err != nil {
		log.Fatalf("Invalid Redis URL: %v", err)
	}
	rdb := redis.NewClient(opt)

	// Hub to manage WebSocket clients
	hub := NewHub()
	go hub.Run()

	// Background Goroutine: Listen to Redis Stream and push to Hub
	go func() {
		lastID := "$" // Start reading from new messages

		for {
			streams, err := rdb.XRead(ctx, &redis.XReadArgs{
				Streams: []string{streamKey, lastID},
				Count:   10,
				Block:   0, // Block indefinitely until new data
			}).Result()

			if err != nil {
				log.Printf("Redis XRead error: %v", err)
				time.Sleep(1 * time.Second) // Retry backoff
				continue
			}

			// Process messages
			var flightUpdates []FlightData
			for _, stream := range streams {
				for _, message := range stream.Messages {
					lastID = message.ID

					// The Rust ingestor pushes fields as "data" -> json_string
					// e.g. XADD key * data "{...}"
					dataStr, ok := message.Values["data"].(string)
					if !ok {
						log.Printf("Warning: Missing or invalid 'data' field in stream message: %v", message.Values)
						continue
					}

					var flight FlightData
					if err := json.Unmarshal([]byte(dataStr), &flight); err != nil {
						log.Printf("Error unmarshaling flight data: %v", err)
						continue
					}
					flightUpdates = append(flightUpdates, flight)
				}
			}

			// If we have updates, broadcast them as a batch to WS clients
			if len(flightUpdates) > 0 {
				bytes, err := json.Marshal(flightUpdates)
				if err == nil {
					hub.Broadcast <- bytes
				}
			}
		}
	}()

	// WebSocket Route
	app.Get("/ws", websocket.New(func(c *websocket.Conn) {
		client := &Client{Hub: hub, Conn: c, Send: make(chan []byte, 256)}
		client.Hub.Register <- client

		defer func() {
			client.Hub.Unregister <- client
			c.Close()
		}()

		for msg := range client.Send {
			if err := c.WriteMessage(websocket.TextMessage, msg); err != nil {
				break
			}
		}
	}))

	log.Printf("Server starting on port %s", port)
	log.Fatal(app.Listen(":" + port))
}

func getEnv(key, fallback string) string {
	if value, exists := os.LookupEnv(key); exists {
		return value
	}
	return fallback
}
