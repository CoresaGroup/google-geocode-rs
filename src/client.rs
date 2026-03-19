use reqwest::Client;
use std::time::Duration;

use crate::error::GeoError;
use crate::models::*;

const GEOCODE_URL: &str = "https://maps.googleapis.com/maps/api/geocode/json";
const AUTOCOMPLETE_URL: &str = "https://maps.googleapis.com/maps/api/place/autocomplete/json";
const PLACE_DETAILS_URL: &str = "https://maps.googleapis.com/maps/api/place/details/json";

/// Google Maps API client for geocoding and places.
pub struct GoogleMapsClient {
    api_key: String,
    http: Client,
}

impl GoogleMapsClient {
    /// Create a new client with the given API key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            http: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .expect("HTTP client"),
        }
    }

    /// Create with a custom reqwest Client (for reuse/connection pooling).
    pub fn with_client(api_key: impl Into<String>, client: Client) -> Self {
        Self {
            api_key: api_key.into(),
            http: client,
        }
    }

    // ─── Geocoding ───

    /// Geocode a free-text address to coordinates.
    pub async fn geocode(&self, address: &str) -> Result<GeoResult, GeoError> {
        if address.trim().is_empty() {
            return Err(GeoError::InvalidInput("address is empty".into()));
        }

        let resp: GeocodeResponse = self
            .http
            .get(GEOCODE_URL)
            .query(&[("address", address), ("key", &self.api_key)])
            .send()
            .await?
            .json()
            .await?;

        check_status(&resp.status, resp.error_message.as_deref())?;

        resp.results
            .into_iter()
            .next()
            .map(parse_geocode_result)
            .ok_or(GeoError::NoResults)
    }

    /// Geocode with structured address components (more precise).
    pub async fn geocode_structured(
        &self,
        street: &str,
        city: &str,
        state: &str,
        zip_code: &str,
        country: &str,
    ) -> Result<GeoResult, GeoError> {
        let parts: Vec<&str> = [street, city, state, zip_code, country]
            .into_iter()
            .filter(|s| !s.trim().is_empty())
            .collect();

        if parts.is_empty() {
            return Err(GeoError::InvalidInput("at least one address field required".into()));
        }

        let address = parts.join(", ");

        let mut params = vec![
            ("address", address.as_str()),
            ("key", &self.api_key),
        ];

        // Add country bias if provided
        if !country.is_empty() {
            let code = country_to_code(country);
            if !code.is_empty() {
                params.push(("region", code));
            }
        }

        let resp: GeocodeResponse = self
            .http
            .get(GEOCODE_URL)
            .query(&params)
            .send()
            .await?
            .json()
            .await?;

        check_status(&resp.status, resp.error_message.as_deref())?;

        resp.results
            .into_iter()
            .next()
            .map(parse_geocode_result)
            .ok_or(GeoError::NoResults)
    }

    /// Reverse geocode: coordinates to address.
    pub async fn reverse_geocode(&self, lat: f64, lng: f64) -> Result<GeoResult, GeoError> {
        let latlng = format!("{lat},{lng}");

        let resp: GeocodeResponse = self
            .http
            .get(GEOCODE_URL)
            .query(&[("latlng", latlng.as_str()), ("key", &self.api_key)])
            .send()
            .await?
            .json()
            .await?;

        check_status(&resp.status, resp.error_message.as_deref())?;

        resp.results
            .into_iter()
            .next()
            .map(parse_geocode_result)
            .ok_or(GeoError::NoResults)
    }

    // ─── Places Autocomplete ───

    /// Get address autocomplete suggestions.
    /// `country_code` is optional ISO 3166-1 alpha-2 (e.g. "ar" for Argentina).
    pub async fn autocomplete(
        &self,
        input: &str,
        country_code: Option<&str>,
    ) -> Result<Vec<AutocompleteSuggestion>, GeoError> {
        if input.trim().is_empty() {
            return Err(GeoError::InvalidInput("input is empty".into()));
        }

        let mut params = vec![
            ("input", input),
            ("key", &self.api_key),
            ("types", "address"),
        ];

        let components_filter;
        if let Some(cc) = country_code {
            components_filter = format!("country:{cc}");
            params.push(("components", &components_filter));
        }

        let resp: AutocompleteResponse = self
            .http
            .get(AUTOCOMPLETE_URL)
            .query(&params)
            .send()
            .await?
            .json()
            .await?;

        check_status(&resp.status, resp.error_message.as_deref())?;

        Ok(resp
            .predictions
            .into_iter()
            .map(|p| {
                let (main, secondary) = match p.structured_formatting {
                    Some(sf) => (
                        sf.main_text.unwrap_or_default(),
                        sf.secondary_text.unwrap_or_default(),
                    ),
                    None => (p.description.clone(), String::new()),
                };
                AutocompleteSuggestion {
                    place_id: p.place_id,
                    description: p.description,
                    main_text: main,
                    secondary_text: secondary,
                }
            })
            .collect())
    }

    // ─── Place Details ───

    /// Get detailed info for a place by place_id (from autocomplete or geocode).
    pub async fn place_details(&self, place_id: &str) -> Result<PlaceDetails, GeoError> {
        if place_id.is_empty() {
            return Err(GeoError::InvalidInput("place_id is empty".into()));
        }

        let resp: PlaceDetailsResponse = self
            .http
            .get(PLACE_DETAILS_URL)
            .query(&[
                ("place_id", place_id),
                ("key", &self.api_key),
                ("fields", "place_id,name,formatted_address,geometry,address_components,types,url"),
            ])
            .send()
            .await?
            .json()
            .await?;

        check_status(&resp.status, resp.error_message.as_deref())?;

        let r = resp.result.ok_or(GeoError::NoResults)?;

        Ok(PlaceDetails {
            place_id: r.place_id,
            name: r.name.unwrap_or_default(),
            formatted_address: r.formatted_address.unwrap_or_default(),
            lat: r.geometry.location.lat,
            lng: r.geometry.location.lng,
            types: r.types,
            components: parse_components(&r.address_components),
            url: r.url,
        })
    }
}

// ─── Helpers ───

fn check_status(status: &str, error_message: Option<&str>) -> Result<(), GeoError> {
    match status {
        "OK" | "ZERO_RESULTS" => Ok(()),
        _ => Err(GeoError::Api {
            status: status.to_string(),
            message: error_message.unwrap_or("Unknown error").to_string(),
        }),
    }
}

fn parse_geocode_result(r: GeocodeResult) -> GeoResult {
    GeoResult {
        lat: r.geometry.location.lat,
        lng: r.geometry.location.lng,
        formatted_address: r.formatted_address,
        place_id: r.place_id,
        location_type: r.geometry.location_type.unwrap_or_else(|| "UNKNOWN".into()),
        types: r.types,
        components: parse_components(&r.address_components),
    }
}

fn parse_components(components: &[AddressComponent]) -> AddressComponents {
    let mut result = AddressComponents::default();

    for c in components {
        let types = &c.types;
        if types.contains(&"street_number".to_string()) {
            result.street_number = Some(c.long_name.clone());
        } else if types.contains(&"route".to_string()) {
            result.street = Some(c.long_name.clone());
        } else if types.contains(&"locality".to_string()) {
            result.city = Some(c.long_name.clone());
        } else if types.contains(&"administrative_area_level_1".to_string()) {
            result.state = Some(c.long_name.clone());
        } else if types.contains(&"country".to_string()) {
            result.country = Some(c.long_name.clone());
            result.country_code = Some(c.short_name.clone());
        } else if types.contains(&"postal_code".to_string()) {
            result.postal_code = Some(c.long_name.clone());
        } else if types.contains(&"sublocality_level_1".to_string())
            || types.contains(&"neighborhood".to_string())
        {
            result.neighborhood = Some(c.long_name.clone());
        }
    }

    result
}

fn country_to_code(country: &str) -> &str {
    match country.to_lowercase().as_str() {
        "argentina" | "ar" => "ar",
        "brasil" | "brazil" | "br" => "br",
        "chile" | "cl" => "cl",
        "uruguay" | "uy" => "uy",
        "paraguay" | "py" => "py",
        "colombia" | "co" => "co",
        "peru" | "pe" => "pe",
        "mexico" | "mx" => "mx",
        _ => "",
    }
}
