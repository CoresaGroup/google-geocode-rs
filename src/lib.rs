//! Google Maps Geocoding & Places API client.
//!
//! # Usage
//! ```rust,no_run
//! use google_geocode::GoogleMapsClient;
//!
//! # async fn example() {
//! let client = GoogleMapsClient::new("YOUR_API_KEY");
//!
//! // Geocode an address
//! let result = client.geocode("Bolívar 1150, Posadas, Misiones, Argentina").await.unwrap();
//! println!("Lat: {}, Lng: {}", result.lat, result.lng);
//! println!("Maps URL: {}", result.maps_url());
//!
//! // Reverse geocode
//! let address = client.reverse_geocode(-27.3676, -55.8873).await.unwrap();
//! println!("Address: {}", address.formatted_address);
//!
//! // Autocomplete (Places API)
//! let suggestions = client.autocomplete("Bolivar 1150 Posadas", Some("ar")).await.unwrap();
//! for s in &suggestions {
//!     println!("{}", s.description);
//! }
//!
//! // Place details
//! let details = client.place_details(&suggestions[0].place_id).await.unwrap();
//! println!("Lat: {}, Lng: {}", details.lat, details.lng);
//! # }
//! ```

mod client;
mod error;
mod models;

pub use client::GoogleMapsClient;
pub use error::GeoError;
pub use models::*;
