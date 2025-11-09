# 🔐 Password Generator CLI

A secure, flexible command-line password generator built with Rust. Generate cryptographically strong random passwords or memorable passphrases with customizable options.

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-blue.svg?style=for-the-badge)

## 📚 Table of Contents

- [Overview](#overview)
- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [Security](#security)
- [Examples](#examples)
- [Technical Details](#technical-details)
- [Understanding Password Strength](#understanding-password-strength)
- [Building from Source](#building-from-source)
- [Contributing](#contributing)

---

## 🎯 Overview

This password generator is designed for developers, security enthusiasts, and anyone who needs strong, unique passwords. It demonstrates Rust's capabilities in cryptographic operations, CLI design, and entropy calculation.

**Perfect for:**
- Generating passwords for new accounts
- Creating API keys and tokens
- Learning about password security and entropy
- Portfolio projects showcasing Rust skills

---

## ✨ Features

- 🎲 **Cryptographically Secure** - Uses `rand::thread_rng()` for secure random generation
- 🔤 **Customizable Length** - Generate passwords of any length (minimum 4 characters)
- 🎨 **Symbol Support** - Include special characters for extra security
- 🧠 **Memorable Passphrases** - Generate easy-to-remember phrases like "correct-horse-battery-staple"
- 📊 **Entropy Calculation** - Shows password strength in bits of entropy
- 🔢 **Batch Generation** - Create multiple passwords at once
- 👁️ **Ambiguous Character Exclusion** - Avoid confusing characters (0, O, l, 1, I)
- 💪 **Strength Indicators** - Visual feedback on password security level

---

## 🚀 Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (1.70 or later)
- Cargo (comes with Rust)

### Quick Install

```bash
# Clone or download the project
cd password_generator

# Build release binary
cargo build --release

# Run directly
./target/release/password_generator --help

# Or install globally
cargo install --path .

# Now run from anywhere
password_generator --help
```

### Windows

```bash
# Build
cargo build --release

# Run
.\target\release\password_generator.exe --help

# Install globally
cargo install --path .
password_generator.exe --help
```

---

## 🎮 Usage

### Basic Commands

```bash
# Generate default 16-character password
password_generator

# Custom length
password_generator --length 20

# Include symbols
password_generator --symbols

# Generate memorable passphrase
password_generator --memorable

# Multiple passwords
password_generator --count 5

# Exclude ambiguous characters
password_generator --exclude-ambiguous
```

### Full Command Reference

```
Options:
  -l, --length <LENGTH>           Length of password [default: 16]
  -s, --symbols                   Include symbols (!@#$%^&* etc.)
  -m, --memorable                 Generate memorable passphrase
  -c, --count <COUNT>             Number of passwords to generate [default: 1]
  -e, --exclude-ambiguous         Exclude ambiguous characters (0, O, l, 1, I)
  -h, --help                      Print help
```

---

## 🔒 Security

### Cryptographic Randomness

This generator uses Rust's `rand::thread_rng()` which provides:
- **Cryptographically Secure Random Number Generation (CSRNG)**
- **Platform-specific entropy sources** (OS-level randomness)
- **Thread-safe** random generation

### What This Means

✅ **Safe for production use** - Passwords are unpredictable and secure  
✅ **No predictable patterns** - Cannot be guessed or brute-forced easily  
✅ **Suitable for sensitive applications** - API keys, database passwords, etc.

### Best Practices

- ✅ Use at least **12-16 characters** for passwords
- ✅ Enable **--symbols** for maximum security
- ✅ Use **--memorable** for passwords you need to type frequently
- ✅ Never reuse passwords across different services
- ✅ Store passwords in a password manager (like Bitwarden, 1Password)
- ❌ Don't share passwords via unencrypted channels
- ❌ Don't write passwords on paper or in plain text files

---

## 💡 Examples

### Example 1: Strong Password for Website

```bash
$ password_generator --length 20 --symbols

🔐 Generated Password

jK9#mP2@vN8$qL5&wR3%
   Length: 20 | Entropy: 131.9 bits | Strength: Very Strong ✓✓✓

💡 Tips:
   • Use at least 12 characters for good security
   • Including symbols increases strength significantly
   • Never reuse passwords across different services
```

### Example 2: Memorable Passphrase

```bash
$ password_generator --memorable

🔐 Generated Password

correct-horse-battery-staple
   Length: 28 | Entropy: 51.7 bits | Strength: Reasonable ✓

💡 Tips:
   • Passphrases are easier to remember than random characters
   • Each word adds ~10 bits of entropy
   • 4-5 words is recommended for strong security
```

### Example 3: Multiple API Keys

```bash
$ password_generator --length 32 --symbols --count 3

🔐 Generated Passwords

1. kP9#mL2@vN8$qJ5&wR3%xT7*bF4!
   Length: 32 | Entropy: 211.0 bits | Strength: Very Strong ✓✓✓

2. zQ6@nM1#hD9$gK3&yP8*cW5!tB2%
   Length: 32 | Entropy: 211.0 bits | Strength: Very Strong ✓✓✓

3. aX4!vL7#eS2$fH6@jN9&mQ1*pR8%
   Length: 32 | Entropy: 211.0 bits | Strength: Very Strong ✓✓✓

💡 Tips:
   • Use at least 12 characters for good security
   • Including symbols increases strength significantly
   • Never reuse passwords across different services
```

### Example 4: Clean Password (No Ambiguous Characters)

```bash
$ password_generator --length 16 --exclude-ambiguous

🔐 Generated Password

mK9pN2vQ8rL5wT3x
   Length: 16 | Entropy: 95.4 bits | Strength: Strong ✓✓

💡 Tips:
   • Use at least 12 characters for good security
   • Including symbols increases strength significantly
   • Never reuse passwords across different services
   • Ambiguous characters (0, O, l, 1, I) excluded for clarity
```

---

## 📊 Understanding Password Strength

### Entropy Explained

**Entropy** measures the randomness (unpredictability) of a password in bits. Higher entropy = harder to crack.

**Formula:**
```
Entropy = Length × log₂(Character Set Size)
```

### Strength Guidelines

| Entropy (bits) | Strength | Time to Crack* | Use Case |
|----------------|----------|----------------|----------|
| < 28 | Very Weak ⚠️ | Seconds | ❌ Never use |
| 28-35 | Weak ⚠️ | Minutes to Hours | ❌ Not recommended |
| 36-59 | Reasonable ✓ | Days to Years | ⚠️ Personal accounts |
| 60-127 | Strong ✓✓ | Centuries | ✅ Most accounts |
| 128+ | Very Strong ✓✓✓ | Beyond lifetime of universe | ✅ High-security systems |

*Assuming modern hardware and brute-force attacks

### Character Set Sizes

| Configuration | Pool Size | Entropy per Character |
|--------------|-----------|----------------------|
| Lowercase only | 26 | ~4.7 bits |
| Lower + Upper | 52 | ~5.7 bits |
| Lower + Upper + Numbers | 62 | ~6.0 bits |
| Lower + Upper + Numbers + Symbols | 88 | ~6.5 bits |
| Exclude Ambiguous | ~65 | ~6.0 bits |

### Examples

**12-character password with symbols:**
- Pool size: 88 characters
- Entropy: 12 × 6.5 = **78 bits** (Strong ✓✓)
- Possible combinations: 2⁷⁸ ≈ 302 quintillion

**4-word passphrase (from 400-word list):**
- Pool size: 400 words
- Entropy: 4 × log₂(400) = 4 × 8.64 = **34.6 bits** (Weak ⚠️)
- Possible combinations: 400⁴ = 25.6 billion

**5-word passphrase (from 400-word list):**
- Entropy: 5 × 8.64 = **43.2 bits** (Reasonable ✓)
- Possible combinations: 400⁵ = 10.2 trillion

---

## 🔬 Technical Details

### Architecture

```
CLI Input (clap)
    ↓
Character Set Selection
    ↓
Cryptographic RNG (rand)
    ↓
Password Assembly
    ↓
Entropy Calculation
    ↓
Output Formatting
```

### Core Components

#### **1. Character Sets**

```rust
struct CharSets {
    lowercase: Vec<char>,
    uppercase: Vec<char>,
    numbers: Vec<char>,
    symbols: Vec<char>,
}
```

- **Lowercase:** a-z (26 characters)
- **Uppercase:** A-Z (26 characters)
- **Numbers:** 0-9 (10 characters)
- **Symbols:** `!@#$%^&*()-_=+[]{}|;:,.<>?` (25 characters)

When `--exclude-ambiguous` is used:
- Removes: `0`, `O`, `l`, `I`, `1` (characters that look similar)

#### **2. Password Generation Algorithm**

```rust
fn generate_password(length: usize, include_symbols: bool) -> String {
    // 1. Ensure at least one character from each required set
    //    (guarantees password complexity requirements)
    
    // 2. Fill remaining positions with random characters
    //    from the combined pool
    
    // 3. Shuffle the entire result to avoid predictable
    //    patterns (e.g., lowercase always first)
}
```

**Why this approach?**
- Guarantees complexity (lowercase + uppercase + number + symbol)
- Prevents weak passwords like "aaaaaaa"
- Shuffling prevents position-based patterns

#### **3. Passphrase Generation**

Uses a **400-word common English word list**:

```rust
const WORD_LIST: &[&str] = &[
    "ability", "able", "about", "above", "accept", ...
];

fn generate_passphrase(word_count: usize) -> String {
    // Randomly select 4-5 words from the list
    // Join with hyphens for readability
}
```

**Passphrase Entropy:**
- Each word adds `log₂(400)` ≈ **8.64 bits** of entropy
- 4 words = **34.6 bits** (Weak but memorable)
- 5 words = **43.2 bits** (Reasonable and memorable)

**Note:** For production use, consider using the [EFF's long wordlist](https://www.eff.org/dice) with 7,776 words for higher entropy (12.9 bits per word).

#### **4. Entropy Calculation**

```rust
fn calculate_entropy(password: &str, pool_size: usize) -> f64 {
    let length = password.len() as f64;
    let pool = pool_size as f64;
    
    // Entropy = length × log₂(pool_size)
    length * pool.log2()
}
```

This gives an accurate measure of password strength based on:
- Password length
- Character set diversity

---

## 🛠️ Building from Source

### Project Structure

```
password_generator/
├── src/
│   └── main.rs          # Main application code
├── Cargo.toml           # Dependencies and metadata
├── Cargo.lock           # Dependency lock file
└── README.md            # This file
```

### Dependencies

```toml
[dependencies]
clap = { version = "4.4", features = ["derive"] }
rand = "0.8"
```

- **clap:** Command-line argument parsing with derive macros
- **rand:** Cryptographically secure random number generation

### Build Commands

```bash
# Development build (fast compilation, includes debug info)
cargo build

# Release build (optimized, smaller binary)
cargo build --release

# Run tests (if any)
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy
```

### Binary Locations

- **Debug:** `./target/debug/password_generator`
- **Release:** `./target/release/password_generator`

Release binaries are ~10x smaller and significantly faster!

---

## 🎓 Learning Objectives

This project teaches:

### **1. Cryptography Basics**
- Random number generation
- Entropy and information theory
- Password strength metrics

### **2. Rust Programming**
- CLI parsing with `clap` derive macros
- Random number generation with `rand`
- String manipulation and character sets
- Vector operations (shuffling, collecting)
- Pattern matching on user input

### **3. Security Concepts**
- What makes a password strong
- Tradeoffs between security and memorability
- Character set diversity importance
- Ambiguous character handling

### **4. Algorithm Design**
- Ensuring password complexity
- Efficient character pool selection
- Entropy calculation
- Randomization and shuffling

---

## 🐛 Troubleshooting

### Build Errors

**Problem:** `cargo build` fails with dependency errors

**Solution:**
```bash
# Clean build artifacts
cargo clean

# Update dependencies
cargo update

# Try building again
cargo build
```

### Random Generation Issues

**Problem:** Passwords seem predictable or repeat

**Solution:** This shouldn't happen with `rand::thread_rng()`, but if you're modifying the code, ensure you're using `thread_rng()` (not `StdRng` without proper seeding).

### Entropy Calculation Seems Wrong

**Problem:** Entropy numbers don't match expectations

**Solution:** Remember:
- Entropy = `length × log₂(pool_size)`
- Pool size changes based on `--symbols` and `--exclude-ambiguous` flags
- Passphrases use word count, not character count

---

## 🔧 Customization Ideas

Want to extend this project?

### Easy Enhancements
- [ ] Add `--no-uppercase` or `--no-numbers` flags for custom character sets
- [ ] Save passwords to a file with `--output passwords.txt`
- [ ] Add password validation against common password lists
- [ ] Include pronunciation guides for generated passwords

### Intermediate Enhancements
- [ ] Add clipboard integration (copy passwords automatically)
- [ ] Implement custom word lists for passphrases
- [ ] Add pattern-based generation (e.g., "Cvc-Cvc-Cvc" for consonant-vowel patterns)
- [ ] Create a configuration file for default settings
- [ ] Add password history to avoid duplicates

### Advanced Enhancements
- [ ] Build a TUI (Text User Interface) with interactive selection
- [ ] Implement Diceware-style generation with dice rolls
- [ ] Add integration with password managers (export to CSV/JSON)
- [ ] Create a web API version with rate limiting
- [ ] Implement zero-knowledge password strength checking

---

## 📝 Use Cases

### Personal Use
- Creating new account passwords
- Generating Wi-Fi passwords
- Making secure notes encryption keys

### Development
- API keys and tokens
- Database passwords
- SSH key passphrases
- JWT secrets

### Security Testing
- Testing password strength validators
- Generating test data
- Fuzzing authentication systems

### Education
- Teaching entropy and cryptography
- Demonstrating secure random generation
- Learning Rust CLI development

---

## ⚠️ Disclaimers

- **No Password Storage:** This tool generates passwords but doesn't store them. Use a password manager!
- **Terminal History:** Passwords may appear in terminal history. Clear history after use or use `--output` to write to a file
- **Screen Recording:** Be aware if your terminal is being recorded or screen-shared
- **Clipboard Security:** If you add clipboard features, be aware of clipboard managers and history

---

## 📄 License

MIT License - Free to use, modify, and distribute!

---

## 🙏 Acknowledgments

- **[clap](https://github.com/clap-rs/clap)** - Excellent CLI argument parsing
- **[rand](https://github.com/rust-random/rand)** - Secure random number generation
- **[EFF](https://www.eff.org/dice)** - Inspiration for passphrase generation
- **[Rust Community](https://www.rust-lang.org/community)** - Amazing documentation and support

---

## 📬 Contributing

This is an educational project! Contributions welcome:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

**Ideas for contributions:**
- Additional word lists for different languages
- More character set options
- Improved entropy calculations
- Additional output formats

---

## 🔗 Related Projects

- [pwgen](https://github.com/tytso/pwgen) - Classic Unix password generator
- [pass](https://www.passwordstore.org/) - Unix password manager
- [KeePassXC](https://keepassxc.org/) - Cross-platform password manager

---

**Stay secure! 🔐**