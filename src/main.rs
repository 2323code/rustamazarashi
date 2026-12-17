use std::io::{stdout, Write};

const TAMAZARASHI_URL: &str =
    "https://raw.githubusercontent.com/shinya/pokemon-terminal-art/main/256color/rs/363.txt";

fn fetch_tamazarashi(url: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::blocking::get(url)?.error_for_status()?.text()?;
    Ok(response)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tamazarashi = fetch_tamazarashi(TAMAZARASHI_URL)?;
    // 取得したバイト列を直接出力する
    stdout().write_all(tamazarashi.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;

    #[test]
    fn text_fetch_success() {
        let server = MockServer::start();

        let mock = server.mock(|when, then| {
            when.method(GET).path("/tamazarashi");

            then.status(200).body("Hello, Tamazarashi!");
        });

        let url = format!("{}/tamazarashi", server.base_url());
        let result = fetch_tamazarashi(&url);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Hello, Tamazarashi!");

        mock.assert();
    }

    #[test]
    fn test_fetch_invalid_url() {
        let result = fetch_tamazarashi("invalid-url");

        assert!(result.is_err());
    }
}
