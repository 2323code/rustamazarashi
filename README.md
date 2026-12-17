# Rustamazarashi 🦭

A small Rust CLI application that displays Spheal (Tamazarashi) in your terminal using ANSI escape sequences.

## Usage

Clone the repository:

```bash
git clone https://github.com/2323code/rustamazarashi.git
cd tamazarashi
```

Run the application:

```bash
cargo run
```

A Spheal will appear in your terminal!

## How It Works

1. Fetches the ASCII art text file from GitHub using an HTTP GET request.
2. Reads the response body as a string.
3. Writes the contents directly to standard output.
4. The terminal interprets ANSI escape sequences and displays the colored pixel art.

The application uses [reqwest](https://github.com/seanmonstar/reqwest) for HTTP requests.

## Acknowledgements

Special thanks to [shinya](https://github.com/shinya) for creating [pokemon-terminal-art](https://github.com/shinya/pokemon-terminal-art).

The Spheal artwork is fetched from:　https://github.com/shinya/pokemon-terminal-art/blob/main/256color/rs/363.txt

Please refer to the original repository for its content and copyright information.

## Disclaimer

This is an unofficial fan-made project.

It is not affiliated with, endorsed by, or sponsored by Nintendo, The Pokémon Company, Creatures Inc., or GAME FREAK inc.

Pokémon and all related characters, names, and trademarks belong to their respective owners.

This project is an independent personal learning project and does not claim ownership of any Pokémon-related intellectual property.
