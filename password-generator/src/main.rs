use clap::Parser;
use rand::seq::SliceRandom;

/// A secure password generator with multiple generation modes
/// 
/// Generate strong passwords or memorable passphrases from the command line.
/// All passwords are generated using cryptographically secure random numbers.
#[derive(Parser)]
#[command(name = "Password Generator")]
#[command(about = "Generate secure passwords and passphrases", long_about = None)]
struct Cli {
    /// Length of the password (default: 16)
    #[arg(short, long, default_value_t = 16)]
    length: usize,

    /// Include symbols (!@#$%^&* etc.)
    #[arg(short, long)]
    symbols: bool,

    /// Generate memorable passphrase instead (e.g., "correct-horse-battery-staple")
    #[arg(short, long)]
    memorable: bool,

    /// Number of passwords to generate (default: 1)
    #[arg(short, long, default_value_t = 1)]
    count: usize,

    /// Exclude ambiguous characters (0, O, l, 1, etc.)
    #[arg(short, long)]
    exclude_ambiguous: bool,
}

/// Character sets for password generation
struct CharSets {
    lowercase: Vec<char>,
    uppercase: Vec<char>,
    numbers: Vec<char>,
    symbols: Vec<char>,
}

impl CharSets {
    /// Create standard character sets
    fn new(exclude_ambiguous: bool) -> Self {
        let lowercase = if exclude_ambiguous {
            // Exclude: l, o (can be confused with 1, 0)
            "abcdefghijkmnpqrstuvwxyz".chars().collect()
        } else {
            "abcdefghijklmnopqrstuvwxyz".chars().collect()
        };

        let uppercase = if exclude_ambiguous {
            // Exclude: I, O (can be confused with l, 0)
            "ABCDEFGHJKLMNPQRSTUVWXYZ".chars().collect()
        } else {
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect()
        };

        let numbers = if exclude_ambiguous {
            // Exclude: 0, 1 (can be confused with O, l, I)
            "23456789".chars().collect()
        } else {
            "0123456789".chars().collect()
        };

        let symbols = "!@#$%^&*()-_=+[]{}|;:,.<>?".chars().collect();

        CharSets {
            lowercase,
            uppercase,
            numbers,
            symbols,
        }
    }

    /// Combine character sets into a single pool
    fn get_pool(&self, include_symbols: bool) -> Vec<char> {
        let mut pool = Vec::new();
        pool.extend(&self.lowercase);
        pool.extend(&self.uppercase);
        pool.extend(&self.numbers);
        
        if include_symbols {
            pool.extend(&self.symbols);
        }
        
        pool
    }
}

/// Word list for generating memorable passphrases
/// 
/// These are common English words that are easy to remember.
/// In a real application, you'd load this from a larger file (EFF's word list has 7,776 words).
const WORD_LIST: &[&str] = &[
    "ability", "able", "about", "above", "accept", "according", "account", "across",
    "action", "activity", "actually", "add", "address", "admit", "adult", "affect",
    "after", "again", "against", "agency", "agent", "agree", "agreement", "ahead",
    "air", "all", "allow", "almost", "alone", "along", "already", "also",
    "although", "always", "american", "among", "amount", "analysis", "and", "animal",
    "another", "answer", "any", "anyone", "anything", "appear", "apply", "approach",
    "area", "argue", "arm", "around", "arrive", "art", "article", "artist",
    "assume", "attack", "attention", "attorney", "audience", "author", "authority", "available",
    "avoid", "away", "baby", "back", "bad", "bag", "ball", "bank",
    "bar", "base", "beat", "beautiful", "because", "become", "bed", "before",
    "begin", "behavior", "behind", "believe", "benefit", "best", "better", "between",
    "beyond", "big", "bill", "billion", "bit", "black", "blood", "blue",
    "board", "body", "book", "born", "both", "box", "boy", "break",
    "bring", "brother", "budget", "build", "building", "business", "but", "buy",
    "call", "camera", "campaign", "can", "cancer", "candidate", "capital", "car",
    "card", "care", "career", "carry", "case", "catch", "cause", "cell",
    "center", "central", "century", "certain", "certainly", "chair", "challenge", "chance",
    "change", "character", "charge", "check", "child", "choice", "choose", "church",
    "citizen", "city", "civil", "claim", "class", "clear", "clearly", "close",
    "coach", "cold", "collection", "college", "color", "come", "commercial", "common",
    "community", "company", "compare", "computer", "concern", "condition", "conference", "congress",
    "consider", "consumer", "contain", "continue", "control", "cost", "could", "country",
    "couple", "course", "court", "cover", "create", "crime", "cultural", "culture",
    "cup", "current", "customer", "cut", "dark", "data", "daughter", "day",
    "dead", "deal", "death", "debate", "decade", "decide", "decision", "deep",
    "defense", "degree", "democrat", "democratic", "describe", "design", "despite", "detail",
    "determine", "develop", "development", "die", "difference", "different", "difficult", "dinner",
    "direction", "director", "discover", "discuss", "discussion", "disease", "doctor", "dog",
    "door", "down", "draw", "dream", "drive", "drop", "drug", "during",
    "each", "early", "east", "easy", "eat", "economic", "economy", "edge",
    "education", "effect", "effort", "eight", "either", "election", "else", "employee",
    "end", "energy", "enjoy", "enough", "enter", "entire", "environment", "environmental",
    "especially", "establish", "even", "evening", "event", "ever", "every", "everybody",
    "everyone", "everything", "evidence", "exactly", "example", "executive", "exist", "expect",
    "experience", "expert", "explain", "eye", "face", "fact", "factor", "fail",
    "fall", "family", "far", "fast", "father", "fear", "federal", "feel",
    "feeling", "few", "field", "fight", "figure", "fill", "film", "final",
    "finally", "financial", "find", "fine", "finger", "finish", "fire", "firm",
    "first", "fish", "five", "floor", "fly", "focus", "follow", "food",
    "foot", "for", "force", "foreign", "forget", "form", "former", "forward",
    "four", "free", "friend", "from", "front", "full", "fund", "future",
    "game", "garden", "gas", "general", "generation", "get", "girl", "give",
    "glass", "goal", "good", "government", "great", "green", "ground", "group",
    "grow", "growth", "guess", "gun", "guy", "hair", "half", "hand",
    "hang", "happen", "happy", "hard", "have", "head", "health", "hear",
    "heart", "heat", "heavy", "help", "herself", "high", "him", "himself",
    "history", "hit", "hold", "home", "hope", "hospital", "hot", "hotel",
    "hour", "house", "how", "however", "huge", "human", "hundred", "husband",
];

/// Generate a random password using the specified character sets
/// 
/// Algorithm:
/// 1. Ensure at least one character from each required set (lowercase, uppercase, number, symbol)
/// 2. Fill remaining positions with random characters from the full pool
/// 3. Shuffle the result to avoid predictable patterns
fn generate_password(length: usize, include_symbols: bool, charsets: &CharSets) -> String {
    let mut rng = rand::thread_rng();
    let pool = charsets.get_pool(include_symbols);
    
    // Start with an empty password
    let mut password = Vec::new();
    
    // Ensure we have at least one of each required character type
    // This guarantees password strength
    password.push(*charsets.lowercase.choose(&mut rng).unwrap());
    password.push(*charsets.uppercase.choose(&mut rng).unwrap());
    password.push(*charsets.numbers.choose(&mut rng).unwrap());
    
    if include_symbols {
        password.push(*charsets.symbols.choose(&mut rng).unwrap());
    }
    
    // Fill the rest with random characters from the pool
    while password.len() < length {
        password.push(*pool.choose(&mut rng).unwrap());
    }
    
    // Shuffle to avoid predictable patterns (lowercase first, etc.)
    password.shuffle(&mut rng);
    
    // Convert Vec<char> to String
    password.into_iter().collect()
}

/// Generate a memorable passphrase (e.g., "correct-horse-battery-staple")
/// 
/// Uses the Diceware method: randomly select words and join them with hyphens.
/// 4 words = ~51 bits of entropy (very strong)
/// 5 words = ~64 bits of entropy (extremely strong)
fn generate_passphrase(word_count: usize) -> String {
    let mut rng = rand::thread_rng();
    let mut words = Vec::new();
    
    // Select random words from the word list
    for _ in 0..word_count {
        let word = WORD_LIST.choose(&mut rng).unwrap();
        words.push(*word);
    }
    
    // Join with hyphens for readability
    words.join("-")
}

/// Calculate approximate entropy (bits of randomness) for a password
/// 
/// Entropy = log2(possible_combinations)
/// Higher entropy = harder to crack
/// 
/// Guidelines:
/// - < 28 bits: Very weak
/// - 28-35 bits: Weak
/// - 36-59 bits: Reasonable
/// - 60-127 bits: Strong
/// - 128+ bits: Very strong
fn calculate_entropy(password: &str, include_symbols: bool, exclude_ambiguous: bool) -> f64 {
    let charsets = CharSets::new(exclude_ambiguous);
    let pool_size = charsets.get_pool(include_symbols).len() as f64;
    let length = password.len() as f64;
    
    // Entropy = length * log2(pool_size)
    length * pool_size.log2()
}

fn main() {
    let cli = Cli::parse();
    
    // Validate inputs
    if cli.length < 4 && !cli.memorable {
        eprintln!("❌ Error: Password length must be at least 4 characters");
        std::process::exit(1);
    }
    
    if cli.count < 1 {
        eprintln!("❌ Error: Count must be at least 1");
        std::process::exit(1);
    }
    
    println!("\n🔐 Generated Password{}\n", if cli.count > 1 { "s" } else { "" });
    
    // Generate the requested number of passwords
    for i in 0..cli.count {
        let password = if cli.memorable {
            // Generate passphrase (4-5 words based on desired length)
            let word_count = if cli.length > 20 { 5 } else { 4 };
            generate_passphrase(word_count)
        } else {
            // Generate traditional password
            let charsets = CharSets::new(cli.exclude_ambiguous);
            generate_password(cli.length, cli.symbols, &charsets)
        };
        
        // Calculate strength
        let entropy = if cli.memorable {
            // For passphrases, calculate based on word list size
            let word_count = password.split('-').count() as f64;
            word_count * (WORD_LIST.len() as f64).log2()
        } else {
            calculate_entropy(&password, cli.symbols, cli.exclude_ambiguous)
        };
        
        // Display password with numbering if multiple
        if cli.count > 1 {
            print!("{}. ", i + 1);
        }
        
        println!("{}", password);
        
        // Show strength indicator
        let strength = if entropy < 28.0 {
            "Very Weak ⚠️"
        } else if entropy < 36.0 {
            "Weak ⚠️"
        } else if entropy < 60.0 {
            "Reasonable ✓"
        } else if entropy < 128.0 {
            "Strong ✓✓"
        } else {
            "Very Strong ✓✓✓"
        };
        
        println!("   Length: {} | Entropy: {:.1} bits | Strength: {}", 
                 password.len(), entropy, strength);
        
        if cli.count > 1 {
            println!(); // Extra spacing between multiple passwords
        }
    }
    
    // Show helpful tips
    println!("\n💡 Tips:");
    if cli.memorable {
        println!("   • Passphrases are easier to remember than random characters");
        println!("   • Each word adds ~10 bits of entropy");
        println!("   • 4-5 words is recommended for strong security");
    } else {
        println!("   • Use at least 12 characters for good security");
        println!("   • Including symbols increases strength significantly");
        println!("   • Never reuse passwords across different services");
    }
    
    if cli.exclude_ambiguous {
        println!("   • Ambiguous characters (0, O, l, 1, I) excluded for clarity");
    }
    
    println!();
}