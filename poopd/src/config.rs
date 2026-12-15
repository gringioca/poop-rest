use clap::{Parser, Subcommand};
use std::net::IpAddr;

/// API server for poop-rest.
#[derive(Debug, Parser)]
pub(crate) struct Config {
    /// IP address on which to listen.
    #[arg(long, default_value = "::1")]
    pub(crate) ip: IpAddr,

    /// Port on which to listen.
    #[arg(long, default_value_t = 3000)]
    pub(crate) port: u16,

    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Print the OpenAPI document as YAML.
    Openapi,
    /// Print the OpenAPI document as JSON.
    #[command(name = "openapi.json")]
    OpenapiJson,
    /// Print the OpenAPI document as YAML.
    #[command(name = "openapi.yaml")]
    OpenapiYaml,
    /// Print the OpenAPI document as YAML.
    #[command(name = "openapi.yml")]
    OpenapiYml,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_server_configuration() {
        let default = Config::try_parse_from(["poopd"]).unwrap();
        assert_eq!(default.ip, "::1".parse::<IpAddr>().unwrap());
        assert_eq!(default.port, 3000);
        let ipv4 = Config::try_parse_from(["poopd", "--ip", "127.0.0.1"]).unwrap();
        assert_eq!(ipv4.ip, "127.0.0.1".parse::<IpAddr>().unwrap());
        assert_eq!(ipv4.port, 3000);
        let ipv6 = Config::try_parse_from(["poopd", "--ip", "::", "--port", "8080"]).unwrap();
        assert_eq!(ipv6.ip, "::".parse::<IpAddr>().unwrap());
        assert_eq!(ipv6.port, 8080);
        let port = Config::try_parse_from(["poopd", "--port", "0"]).unwrap();
        assert_eq!(port.ip, default.ip);
        assert_eq!(port.port, 0);
    }

    #[test]
    fn rejects_invalid_configuration() {
        for args in [["poopd", "--ip", "localhost"], ["poopd", "--port", "65536"]] {
            assert!(Config::try_parse_from(args).is_err());
        }
    }
}
