/// Example demonstrating configuration file merging with serde_json and toml
///
/// This example shows how to merge configuration from multiple sources,
/// such as default config, user config, and environment-specific overrides.
///
/// Run with: cargo run --example config_merging --features "serde_json toml"

#[cfg(any(feature = "serde_json", feature = "toml"))]
use deepmerge::prelude::*;

#[cfg(feature = "serde_json")]
fn json_config_example() {
    use serde_json::json;
    
    println!("=== JSON Configuration Merging ===\n");
    
    // Base configuration (e.g., from default config file)
    let mut config = json!({
        "app": {
            "name": "my-service",
            "version": "1.0.0",
            "debug": false
        },
        "server": {
            "host": "0.0.0.0",
            "port": 8080,
            "timeout": 30
        },
        "database": {
            "host": "localhost",
            "port": 5432,
            "pool": {
                "min": 5,
                "max": 20
            }
        },
        "features": ["auth", "api"],
        "middleware": ["cors", "logging"]
    });
    
    println!("Base config:");
    println!("{}\n", serde_json::to_string_pretty(&config).unwrap());
    
    // User configuration (e.g., from user's config file)
    let user_config = json!({
        "app": {
            "debug": true
        },
        "server": {
            "port": 3000
        },
        "database": {
            "host": "db.example.com",
            "credentials": {
                "user": "appuser",
                "password": "secret"
            }
        },
        "features": ["metrics"]
    });
    
    println!("User overrides:");
    println!("{}\n", serde_json::to_string_pretty(&user_config).unwrap());
    
    // Merge user config into base
    deep_merge(&mut config, user_config);
    
    println!("After merging user config:");
    println!("{}\n", serde_json::to_string_pretty(&config).unwrap());
    
    // Environment-specific configuration (e.g., production overrides)
    let env_config = json!({
        "app": {
            "debug": false,
            "environment": "production"
        },
        "server": {
            "host": "api.production.com",
            "ssl": {
                "enabled": true,
                "cert": "/path/to/cert.pem",
                "key": "/path/to/key.pem"
            }
        },
        "database": {
            "pool": {
                "max": 100
            }
        },
        "middleware": ["auth", "rate-limiting"]
    });
    
    println!("Environment (production) overrides:");
    println!("{}\n", serde_json::to_string_pretty(&env_config).unwrap());
    
    // Use a custom policy for production merge
    // - Arrays should be replaced entirely (not appended)
    // - Maps should still overlay
    let prod_policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Union)
        .with_map_merge(MapMerge::Overlay);
    
    config.merge_with_policy(env_config, &prod_policy);
    
    println!("Final production config:");
    println!("{}\n", serde_json::to_string_pretty(&config).unwrap());
    
    // Verify the final configuration
    assert_eq!(config["app"]["name"], "my-service");
    assert_eq!(config["app"]["debug"], false); // Production override
    assert_eq!(config["app"]["environment"], "production");
    assert_eq!(config["server"]["port"], 3000); // User override
    assert_eq!(config["server"]["host"], "api.production.com"); // Env override
    assert_eq!(config["database"]["host"], "db.example.com"); // User override
    assert_eq!(config["database"]["pool"]["min"], 5); // Base default
    assert_eq!(config["database"]["pool"]["max"], 100); // Env override
}

#[cfg(feature = "toml")]
fn toml_config_example() {
    use toml::Value;
    
    println!("=== TOML Configuration Merging ===\n");
    
    // Base configuration
    let mut config: Value = toml::from_str(r#"
        title = "My Application"
        
        [package]
        name = "myapp"
        version = "0.1.0"
        authors = ["original-author"]
        
        [dependencies]
        serde = "1.0"
        tokio = "1.0"
        
        [profile.release]
        opt-level = 2
        debug = false
        
        [[plugins]]
        name = "logger"
        enabled = true
        
        [[plugins]]
        name = "metrics"
        enabled = false
    "#).unwrap();
    
    println!("Base TOML config:");
    println!("{}\n", toml::to_string_pretty(&config).unwrap());
    
    // User additions/overrides
    let user_config: Value = toml::from_str(r#"
        description = "User's custom description"
        
        [package]
        authors = ["additional-author"]
        keywords = ["web", "api"]
        
        [dependencies]
        reqwest = "0.11"
        tokio = "1.35"
        
        [profile.release]
        opt-level = 3
        lto = true
        
        [[plugins]]
        name = "cache"
        enabled = true
    "#).unwrap();
    
    println!("User TOML overrides:");
    println!("{}\n", toml::to_string_pretty(&user_config).unwrap());
    
    // Merge with custom policy for arrays (append authors)
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Append);
    
    config.merge_with_policy(user_config, &policy);
    
    println!("Merged TOML config:");
    println!("{}\n", toml::to_string_pretty(&config).unwrap());
    
    // Verify merged values
    assert_eq!(config["title"].as_str(), Some("My Application"));
    assert_eq!(config["description"].as_str(), Some("User's custom description"));
    assert_eq!(config["dependencies"]["serde"].as_str(), Some("1.0"));
    assert_eq!(config["dependencies"]["tokio"].as_str(), Some("1.35")); // Updated
    assert_eq!(config["dependencies"]["reqwest"].as_str(), Some("0.11")); // Added
    assert_eq!(config["profile"]["release"]["opt-level"].as_integer(), Some(3));
    assert_eq!(config["profile"]["release"]["lto"].as_bool(), Some(true));
    
    // Plugins array was appended
    let plugins = config["plugins"].as_array().unwrap();
    assert_eq!(plugins.len(), 3);
}

fn main() {
    #[cfg(feature = "serde_json")]
    {
        json_config_example();
        println!("\n{}\n", "=".repeat(50));
    }
    
    #[cfg(feature = "toml")]
    {
        toml_config_example();
    }
    
    #[cfg(not(any(feature = "serde_json", feature = "toml")))]
    {
        println!("This example requires either the 'serde_json' or 'toml' feature.");
        println!("Run with: cargo run --example config_merging --features \"serde_json toml\"");
    }
}