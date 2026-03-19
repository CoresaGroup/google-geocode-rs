use google_geocode::GoogleMapsClient;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let api_key = std::env::var("GOOGLE_MAPS_API_KEY").expect("Set GOOGLE_MAPS_API_KEY");
    let client = GoogleMapsClient::new(&api_key);

    // 1. Geocode a free-text address
    println!("=== Geocode ===");
    match client.geocode("Bolívar 1150, Posadas, Misiones, Argentina").await {
        Ok(r) => {
            println!("Address: {}", r.formatted_address);
            println!("Lat: {}, Lng: {}", r.lat, r.lng);
            println!("Precision: {}", r.location_type);
            println!("Maps: {}", r.maps_url());
            if let Some(ref city) = r.components.city {
                println!("City: {city}");
            }
            if let Some(ref state) = r.components.state {
                println!("State: {state}");
            }
            if let Some(ref zip) = r.components.postal_code {
                println!("ZIP: {zip}");
            }
        }
        Err(e) => println!("Error: {e}"),
    }

    // 2. Structured geocode
    println!("\n=== Structured Geocode ===");
    match client
        .geocode_structured("Av. Corrientes 1234", "Buenos Aires", "", "", "Argentina")
        .await
    {
        Ok(r) => {
            println!("Address: {}", r.formatted_address);
            println!("Lat: {}, Lng: {}", r.lat, r.lng);
        }
        Err(e) => println!("Error: {e}"),
    }

    // 3. Reverse geocode
    println!("\n=== Reverse Geocode ===");
    match client.reverse_geocode(-27.3676, -55.8873).await {
        Ok(r) => println!("Address: {}", r.formatted_address),
        Err(e) => println!("Error: {e}"),
    }

    // 4. Autocomplete
    println!("\n=== Autocomplete ===");
    match client.autocomplete("Bolivar 1150 Posadas", Some("ar")).await {
        Ok(suggestions) => {
            for (i, s) in suggestions.iter().enumerate() {
                println!("  {}: {} (place_id: {})", i + 1, s.description, &s.place_id[..20]);
            }

            // 5. Place details from first suggestion
            if let Some(first) = suggestions.first() {
                println!("\n=== Place Details ===");
                match client.place_details(&first.place_id).await {
                    Ok(d) => {
                        println!("Name: {}", d.name);
                        println!("Address: {}", d.formatted_address);
                        println!("Lat: {}, Lng: {}", d.lat, d.lng);
                        if let Some(url) = &d.url {
                            println!("URL: {url}");
                        }
                    }
                    Err(e) => println!("Error: {e}"),
                }
            }
        }
        Err(e) => println!("Error: {e}"),
    }
}
