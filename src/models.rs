use serde::{Deserialize, Serialize};

/// Result of a geocoding operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoResult {
    pub lat: f64,
    pub lng: f64,
    pub formatted_address: String,
    pub place_id: String,
    pub location_type: String,
    pub types: Vec<String>,
    /// Address components (street, city, state, country, postal_code, etc.)
    pub components: AddressComponents,
}

impl GeoResult {
    /// Google Maps URL for this location.
    pub fn maps_url(&self) -> String {
        format!("https://www.google.com/maps?q={},{}", self.lat, self.lng)
    }

    /// Distance in km to another point (Haversine formula).
    pub fn distance_km(&self, other_lat: f64, other_lng: f64) -> f64 {
        let r = 6371.0; // Earth radius in km
        let d_lat = (other_lat - self.lat).to_radians();
        let d_lng = (other_lng - self.lng).to_radians();
        let a = (d_lat / 2.0).sin().powi(2)
            + self.lat.to_radians().cos()
                * other_lat.to_radians().cos()
                * (d_lng / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
        r * c
    }
}

/// Parsed address components.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddressComponents {
    pub street_number: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub country_code: Option<String>,
    pub postal_code: Option<String>,
    pub neighborhood: Option<String>,
}

/// Place autocomplete suggestion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutocompleteSuggestion {
    pub place_id: String,
    pub description: String,
    pub main_text: String,
    pub secondary_text: String,
}

/// Place details result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceDetails {
    pub place_id: String,
    pub name: String,
    pub formatted_address: String,
    pub lat: f64,
    pub lng: f64,
    pub types: Vec<String>,
    pub components: AddressComponents,
    pub url: Option<String>,
}

// ─── Raw Google API response structs (internal) ───

#[derive(Deserialize)]
pub(crate) struct GeocodeResponse {
    pub status: String,
    pub results: Vec<GeocodeResult>,
    pub error_message: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct GeocodeResult {
    pub formatted_address: String,
    pub place_id: String,
    pub geometry: Geometry,
    pub address_components: Vec<AddressComponent>,
    #[serde(default)]
    pub types: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct Geometry {
    pub location: LatLng,
    pub location_type: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

#[derive(Deserialize)]
pub(crate) struct AddressComponent {
    pub long_name: String,
    pub short_name: String,
    pub types: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct AutocompleteResponse {
    pub status: String,
    #[serde(default)]
    pub predictions: Vec<Prediction>,
    pub error_message: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Prediction {
    pub place_id: String,
    pub description: String,
    pub structured_formatting: Option<StructuredFormatting>,
}

#[derive(Deserialize)]
pub(crate) struct StructuredFormatting {
    pub main_text: Option<String>,
    pub secondary_text: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct PlaceDetailsResponse {
    pub status: String,
    pub result: Option<PlaceDetailResult>,
    pub error_message: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct PlaceDetailResult {
    pub place_id: String,
    pub name: Option<String>,
    pub formatted_address: Option<String>,
    pub geometry: Geometry,
    #[serde(default)]
    pub address_components: Vec<AddressComponent>,
    #[serde(default)]
    pub types: Vec<String>,
    pub url: Option<String>,
}
