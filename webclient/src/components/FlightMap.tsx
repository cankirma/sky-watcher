import { useEffect, useState } from 'react';
import { MapContainer, TileLayer, Marker, Popup } from 'react-leaflet';
import 'leaflet/dist/leaflet.css';
import * as turf from '@turf/turf';
import L from 'leaflet';
import type { Point } from 'geojson';

// Fix for default marker icon in leaflet with webpack/vite
import icon from 'leaflet/dist/images/marker-icon.png';
import iconShadow from 'leaflet/dist/images/marker-shadow.png';

let DefaultIcon = L.icon({
    iconUrl: icon,
    shadowUrl: iconShadow,
    iconSize: [25, 41],
    iconAnchor: [12, 41]
});

L.Marker.prototype.options.icon = DefaultIcon;

interface FlightState {
    icao24: string;
    callsign: string | null;
    origin_country: string;
    longitude: number;
    latitude: number;
    velocity: number;
    true_track: number;
    on_ground: boolean;
    geo_altitude: number | null;
    last_contact: number;
}

interface AnimatedFlightState extends FlightState {
    prevLongitude: number;
    prevLatitude: number;
    animationStartTime: number;
}

// Function to create a rotated plane icon
const createPlaneIcon = (rotation: number) => {
    return L.divIcon({
        className: 'plane-icon',
        html: `<div style="transform: rotate(${rotation}deg); font-size: 24px;">✈️</div>`,
        iconSize: [30, 30],
        iconAnchor: [15, 15], // Center the rotation
    });
};

const FlightMap: React.FC = () => {
    const [flights, setFlights] = useState<Map<string, AnimatedFlightState>>(new Map());

    // --- WebSocket Connection ---
    useEffect(() => {
        const wsUrl = import.meta.env.VITE_WS_URL || 'ws://localhost:3000/ws';
        const ws = new WebSocket(wsUrl);

        ws.onopen = () => {
            console.log('WebSocket Connected');
        };

        ws.onmessage = (event) => {
            try {
                const newFlightData: FlightState[] = JSON.parse(event.data);
                setFlights(prevFlights => {
                    const updatedFlights = new Map(prevFlights);
                    newFlightData.forEach(flight => {
                        // Only update if position is valid
                        if (flight.longitude !== undefined && flight.latitude !== undefined) {
                            const existingFlight = updatedFlights.get(flight.icao24);
                            updatedFlights.set(flight.icao24, {
                                ...flight,
                                prevLongitude: existingFlight ? existingFlight.longitude : flight.longitude,
                                prevLatitude: existingFlight ? existingFlight.latitude : flight.latitude,
                                animationStartTime: performance.now(),
                            });
                        }
                    });
                    // Cleanup old flights (optional, not implemented here for simplicity)
                    return updatedFlights;
                });
            } catch (err) {
                console.error("Failed to parse websocket message", err);
            }
        };

        ws.onclose = () => {
            console.log('WebSocket Disconnected');
        };

        ws.onerror = (error) => {
            console.error('WebSocket Error:', error);
        };

        return () => ws.close();
    }, []);

    // Animation Effect to update positions smoothly
    const [animatedFlights, setAnimatedFlights] = useState<AnimatedFlightState[]>([]);

    useEffect(() => {
        let animationFrameId: number;
        const animationDuration = 10000; // 10 seconds

        const animate = () => {
            const now = performance.now();
            const currentAnimatedFlights: AnimatedFlightState[] = [];

            flights.forEach(flight => {
                const elapsedTime = now - flight.animationStartTime;
                let progress = Math.min(1, elapsedTime / animationDuration);

                // If flight is static or new, verify we have movement to interpolate
                if (flight.prevLongitude === flight.longitude && flight.prevLatitude === flight.latitude) {
                    currentAnimatedFlights.push(flight);
                    return;
                }

                const interpolatedPoint = turf.along(
                    turf.lineString([
                        [flight.prevLongitude, flight.prevLatitude],
                        [flight.longitude, flight.latitude],
                    ]),
                    progress * turf.distance(
                        turf.point([flight.prevLongitude, flight.prevLatitude]),
                        turf.point([flight.longitude, flight.latitude])
                    )
                );

                const coords = (interpolatedPoint.geometry as Point).coordinates;

                currentAnimatedFlights.push({
                    ...flight,
                    longitude: coords[0],
                    latitude: coords[1],
                });
            });

            setAnimatedFlights(currentAnimatedFlights);
            animationFrameId = requestAnimationFrame(animate);
        };

        animationFrameId = requestAnimationFrame(animate);
        return () => cancelAnimationFrame(animationFrameId);
    }, [flights]);


    return (
        <MapContainer center={[50, 10]} zoom={4} style={{ height: "100vh", width: "100vw" }}>
            <TileLayer
                attribution='&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors'
                url="https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png"
            />
            {animatedFlights.map((flight) => (
                <Marker
                    key={flight.icao24}
                    position={[flight.latitude, flight.longitude]}
                    icon={createPlaneIcon(flight.true_track)}
                >
                    <Popup>
                        <div>
                            <strong>Flight:</strong> {flight.callsign || flight.icao24}<br />
                            <strong>Country:</strong> {flight.origin_country}<br />
                            <strong>Velocity:</strong> {flight.velocity} m/s<br />
                            <strong>Altitude:</strong> {flight.geo_altitude} m
                        </div>
                    </Popup>
                </Marker>
            ))}
        </MapContainer>
    );
};

export default FlightMap;