use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use url::Url;

#[derive(Serialize, Deserialize, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub enum Cluster {
    Testnet,
    Mainnet,
    Devnet,
    #[default]
    Localnet,
    Debug,
    Custom(String, String),
}

impl FromStr for Cluster {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Cluster> {
        match s.to_lowercase().as_str() {
            "t" | "testnet" => Ok(Cluster::Testnet),
            "m" | "mainnet" => Ok(Cluster::Mainnet),
            "d" | "devnet" => Ok(Cluster::Devnet),
            "l" | "localnet" => Ok(Cluster::Localnet),
            "g" | "debug" => Ok(Cluster::Debug),
            _ if s.starts_with("http") => {
                let http_url = s;

                // Taken from:
                // https://github.com/solana-labs/solana/blob/aea8f0df1610248d29d8ca3bc0d60e9fabc99e31/web3.js/src/util/url.ts

                let mut ws_url = Url::parse(http_url)?;
                if let Some(port) = ws_url.port() {
                    ws_url.set_port(Some(port + 1))
                        .map_err(|_| anyhow!("Unable to set port"))?;
                }
                if ws_url.scheme() == "https" {
                    ws_url.set_scheme("wss")
                        .map_err(|_| anyhow!("Unable to set scheme"))?;
                } else {
                    ws_url.set_scheme("ws")
                        .map_err(|_| anyhow!("Unable to set scheme"))?;
                }


                Ok(Cluster::Custom(http_url.to_string(), ws_url.to_string()))
            }
            _ => Err(anyhow::Error::msg(
                "Cluster must be one of [localnet, testnet, mainnet, devnet] or be an http or https url\n",
            )),
        }
    }
}

impl std::fmt::Display for Cluster {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let clust_str = match self {
            Cluster::Testnet => "testnet",
            Cluster::Mainnet => "mainnet",
            Cluster::Devnet => "devnet",
            Cluster::Localnet => "localnet",
            Cluster::Debug => "debug",
            Cluster::Custom(url, _ws_url) => url,
        };
        write!(f, "{clust_str}")
    }
}

impl Cluster {
    pub fn url(&self) -> &str {
        match self {
            Cluster::Devnet => "https://api.devnet.solana.com",
            Cluster::Testnet => "https://api.testnet.solana.com",
            Cluster::Mainnet => "https://api.mainnet-beta.solana.com",
            Cluster::Localnet => "http://127.0.0.1:8899",
            Cluster::Debug => "http://34.90.18.145:8899",
            Cluster::Custom(url, _ws_url) => url,
        }
    }

    pub fn ws_url(&self) -> &str {
        match self {
            Cluster::Devnet => "wss://api.devnet.solana.com",
            Cluster::Testnet => "wss://api.testnet.solana.com",
            Cluster::Mainnet => "wss://api.mainnet-beta.solana.com",
            Cluster::Localnet => "ws://127.0.0.1:8900",
            Cluster::Debug => "ws://34.90.18.145:8900",
            Cluster::Custom(_url, ws_url) => ws_url,
        }
    }

    /// Returns `true` if this cluster uses TLS (https/wss).
    pub fn is_tls(&self) -> bool {
        self.url().starts_with("https://")
    }

    /// Returns `true` if this is a well-known cluster (not custom).
    pub fn is_known(&self) -> bool {
        !matches!(self, Cluster::Custom(_, _))
    }

    /// Returns `true` if this cluster points to localhost.
    pub fn is_localnet(&self) -> bool {
        matches!(self, Cluster::Localnet)
            || matches!(self, Cluster::Custom(url, _) if
                url.contains("127.0.0.1") || url.contains("localhost"))
    }

    /// Create a custom cluster from separate HTTP and WebSocket URLs.
    ///
    /// # Errors
    ///
    /// Returns an error if either URL is not a valid URL, or if the HTTP URL
    /// doesn't use http/https scheme, or the WS URL doesn't use ws/wss scheme.
    pub fn custom(http_url: impl Into<String>, ws_url: impl Into<String>) -> Result<Self> {
        let http_url = http_url.into();
        let ws_url = ws_url.into();

        let parsed_http = Url::parse(&http_url)?;
        if !matches!(parsed_http.scheme(), "http" | "https") {
            return Err(anyhow!(
                "HTTP URL must use http or https scheme, got: {}",
                parsed_http.scheme()
            ));
        }

        let parsed_ws = Url::parse(&ws_url)?;
        if !matches!(parsed_ws.scheme(), "ws" | "wss") {
            return Err(anyhow!(
                "WebSocket URL must use ws or wss scheme, got: {}",
                parsed_ws.scheme()
            ));
        }

        Ok(Cluster::Custom(http_url, ws_url))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cluster(name: &str, cluster: Cluster) {
        assert_eq!(Cluster::from_str(name).unwrap(), cluster);
    }

    #[test]
    fn test_cluster_parse() {
        test_cluster("testnet", Cluster::Testnet);
        test_cluster("mainnet", Cluster::Mainnet);
        test_cluster("devnet", Cluster::Devnet);
        test_cluster("localnet", Cluster::Localnet);
        test_cluster("debug", Cluster::Debug);
    }

    #[test]
    #[should_panic]
    fn test_cluster_bad_parse() {
        let bad_url = "httq://my_custom_url.test.net";
        Cluster::from_str(bad_url).unwrap();
    }

    #[test]
    fn test_http_port() {
        let url = "http://my-url.com:7000/";
        let cluster = Cluster::from_str(url).unwrap();
        assert_eq!(
            Cluster::Custom(url.to_string(), "ws://my-url.com:7001/".to_string()),
            cluster
        );
    }

    #[test]
    fn test_http_no_port() {
        let url = "http://my-url.com/";
        let cluster = Cluster::from_str(url).unwrap();
        assert_eq!(
            Cluster::Custom(url.to_string(), "ws://my-url.com/".to_string()),
            cluster
        );
    }

    #[test]
    fn test_https_port() {
        let url = "https://my-url.com:7000/";
        let cluster = Cluster::from_str(url).unwrap();
        assert_eq!(
            Cluster::Custom(url.to_string(), "wss://my-url.com:7001/".to_string()),
            cluster
        );
    }
    #[test]
    fn test_https_no_port() {
        let url = "https://my-url.com/";
        let cluster = Cluster::from_str(url).unwrap();
        assert_eq!(
            Cluster::Custom(url.to_string(), "wss://my-url.com/".to_string()),
            cluster
        );
    }

    #[test]
    fn test_upper_case() {
        let url = "http://my-url.com/FooBar";
        let cluster = Cluster::from_str(url).unwrap();
        assert_eq!(
            Cluster::Custom(url.to_string(), "ws://my-url.com/FooBar".to_string()),
            cluster
        );
    }

    #[test]
    fn test_cluster_short_aliases() {
        test_cluster("t", Cluster::Testnet);
        test_cluster("m", Cluster::Mainnet);
        test_cluster("d", Cluster::Devnet);
        test_cluster("l", Cluster::Localnet);
        test_cluster("g", Cluster::Debug);
    }

    #[test]
    fn test_cluster_case_insensitive() {
        test_cluster("Testnet", Cluster::Testnet);
        test_cluster("MAINNET", Cluster::Mainnet);
        test_cluster("DevNet", Cluster::Devnet);
        test_cluster("LOCALNET", Cluster::Localnet);
    }

    #[test]
    fn test_cluster_display() {
        assert_eq!(Cluster::Testnet.to_string(), "testnet");
        assert_eq!(Cluster::Mainnet.to_string(), "mainnet");
        assert_eq!(Cluster::Devnet.to_string(), "devnet");
        assert_eq!(Cluster::Localnet.to_string(), "localnet");
        assert_eq!(Cluster::Debug.to_string(), "debug");
        let custom = Cluster::Custom(
            "http://example.com".into(),
            "ws://example.com".into(),
        );
        assert_eq!(custom.to_string(), "http://example.com");
    }

    #[test]
    fn test_cluster_urls() {
        assert_eq!(Cluster::Devnet.url(), "https://api.devnet.solana.com");
        assert_eq!(Cluster::Devnet.ws_url(), "wss://api.devnet.solana.com");
        assert_eq!(Cluster::Testnet.url(), "https://api.testnet.solana.com");
        assert_eq!(Cluster::Testnet.ws_url(), "wss://api.testnet.solana.com");
        assert_eq!(Cluster::Mainnet.url(), "https://api.mainnet-beta.solana.com");
        assert_eq!(Cluster::Mainnet.ws_url(), "wss://api.mainnet-beta.solana.com");
        assert_eq!(Cluster::Localnet.url(), "http://127.0.0.1:8899");
        assert_eq!(Cluster::Localnet.ws_url(), "ws://127.0.0.1:8900");
    }

    #[test]
    fn test_is_tls() {
        assert!(Cluster::Devnet.is_tls());
        assert!(Cluster::Testnet.is_tls());
        assert!(Cluster::Mainnet.is_tls());
        assert!(!Cluster::Localnet.is_tls());
        assert!(!Cluster::Debug.is_tls());

        let https_custom = Cluster::from_str("https://my-rpc.com/").unwrap();
        assert!(https_custom.is_tls());

        let http_custom = Cluster::from_str("http://my-rpc.com/").unwrap();
        assert!(!http_custom.is_tls());
    }

    #[test]
    fn test_is_known() {
        assert!(Cluster::Devnet.is_known());
        assert!(Cluster::Testnet.is_known());
        assert!(Cluster::Mainnet.is_known());
        assert!(Cluster::Localnet.is_known());
        assert!(Cluster::Debug.is_known());

        let custom = Cluster::from_str("http://my-rpc.com/").unwrap();
        assert!(!custom.is_known());
    }

    #[test]
    fn test_is_localnet() {
        assert!(Cluster::Localnet.is_localnet());
        assert!(!Cluster::Devnet.is_localnet());
        assert!(!Cluster::Mainnet.is_localnet());

        let localhost_custom = Cluster::from_str("http://localhost:8899/").unwrap();
        assert!(localhost_custom.is_localnet());

        let loopback_custom = Cluster::from_str("http://127.0.0.1:8899/").unwrap();
        assert!(loopback_custom.is_localnet());

        let remote_custom = Cluster::from_str("http://my-rpc.com/").unwrap();
        assert!(!remote_custom.is_localnet());
    }

    #[test]
    fn test_custom_constructor() {
        let cluster = Cluster::custom("http://example.com", "ws://example.com").unwrap();
        assert_eq!(cluster.url(), "http://example.com");
        assert_eq!(cluster.ws_url(), "ws://example.com");
    }

    #[test]
    fn test_custom_constructor_validates_http_scheme() {
        let result = Cluster::custom("ftp://example.com", "ws://example.com");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("http or https"));
    }

    #[test]
    fn test_custom_constructor_validates_ws_scheme() {
        let result = Cluster::custom("http://example.com", "http://example.com");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("ws or wss"));
    }

    #[test]
    fn test_cluster_ordering() {
        // Cluster derives Ord, verify it works
        let mut clusters = vec![Cluster::Mainnet, Cluster::Devnet, Cluster::Testnet];
        clusters.sort();
        assert_eq!(clusters[0], Cluster::Testnet);
    }

    #[test]
    fn test_cluster_default() {
        assert_eq!(Cluster::default(), Cluster::Localnet);
    }

    #[test]
    fn test_invalid_cluster_names() {
        assert!(Cluster::from_str("invalid").is_err());
        assert!(Cluster::from_str("").is_err());
        assert!(Cluster::from_str("ftp://example.com").is_err());
    }

    #[test]
    fn test_cluster_roundtrip_display_parse() {
        // Known clusters can roundtrip through Display + FromStr
        for cluster in [
            Cluster::Testnet,
            Cluster::Mainnet,
            Cluster::Devnet,
            Cluster::Localnet,
            Cluster::Debug,
        ] {
            let s = cluster.to_string();
            let parsed = Cluster::from_str(&s).unwrap();
            assert_eq!(cluster, parsed);
        }
    }

    #[test]
    fn test_cluster_clone_eq() {
        let cluster = Cluster::Devnet;
        let cloned = cluster.clone();
        assert_eq!(cluster, cloned);

        let custom1 = Cluster::Custom("http://a.com".into(), "ws://a.com".into());
        let custom2 = Cluster::Custom("http://a.com".into(), "ws://a.com".into());
        assert_eq!(custom1, custom2);

        let custom3 = Cluster::Custom("http://b.com".into(), "ws://b.com".into());
        assert_ne!(custom1, custom3);
    }

    #[test]
    fn test_http_with_path() {
        let url = "http://my-url.com:8899/custom/path";
        let cluster = Cluster::from_str(url).unwrap();
        assert_eq!(
            Cluster::Custom(
                url.to_string(),
                "ws://my-url.com:8900/custom/path".to_string()
            ),
            cluster
        );
    }
}
