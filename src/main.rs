use clap::{Parser, Subcommand};
mod crypto;
mod secret;
mod storage;
mod vault;

#[derive(Parser)]
#[command(name = "vault")]
#[command(about = "A secure vault for your secrets", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Set the master password
    SetPassword,

    /// Add a new secret
    Add {
        /// Name of the secret
        name: String,

        /// Content (optional, will prompt if not provided)
        #[arg(short, long)]
        content: Option<String>,

        /// Tags (comma-separated)
        #[arg(short, long)]
        tags: Option<String>,
    },

    /// List all secrets
    List {
        /// Filter by tag
        #[arg(short, long)]
        tag: Option<String>,
    },

    /// Get a specific secret
    Get {
        /// Name of the secret
        name: String,
    },

    /// Remove a secret
    Remove {
        /// Name of the secret
        name: String,
    },
}

fn main() {
    let cli = Cli::parse();

    let password = rpassword::prompt_password("Master password: ").unwrap();

    let mut vault = storage::load_vault_default(&password);

    match cli.command {
        Commands::SetPassword => {
            let new_password = rpassword::prompt_password("New master password: ").unwrap();
            let confirm = rpassword::prompt_password("Confirm master password: ").unwrap();
            if new_password != confirm {
                eprintln!("✗ Passwords do not match");
                return;
            }

            // Re-encripta cada secret com a nova senha
            for secret in vault.secrets_mut() {
                match crypto::decrypt(&secret.content, &password) {
                    Ok(plaintext) => secret.content = crypto::encrypt(&plaintext, &new_password),
                    Err(e) => {
                        eprintln!("✗ Error re-encrypting secret '{}': {e}", secret.name);
                        return;
                    }
                }
            }

            match storage::save_vault_default(&vault, &new_password) {
                Ok(_) => println!("✓ Master password changed"),
                Err(e) => eprintln!("✗ Error saving: {e}"),
            }
        }

        Commands::Add {
            name,
            content,
            tags,
        } => {
            println!("Adding secret: {name}");
            let content = match content {
                Some(content) => content,
                None => {
                    println!("Enter secret content:");
                    let mut content = String::new();
                    std::io::stdin().read_line(&mut content).unwrap();
                    content
                }
            };
            let tags = match tags {
                Some(tags) => tags.split(',').map(|s| s.to_string()).collect(),
                None => vec![],
            };
            let content_encrypted = crypto::encrypt(content.trim(), &password);
            vault.add_secret(secret::Secret::new(name.clone(), content_encrypted, tags));
            match storage::save_vault_default(&vault, &password) {
                Ok(_) => println!("✓ Secret '{name}' added"),
                Err(e) => eprintln!("✗ Error saving: {e}"),
            }
        }

        Commands::List { tag } => {
            println!("Name | Tags | Created At");

            let secrets = vault.get_secrets(tag.as_deref());

            for secret in secrets {
                println!("{secret}");
            }
        }

        Commands::Get { name } => match vault.get_secret(&name) {
            Some(secret) => match crypto::decrypt(&secret.content, &password) {
                Ok(plaintext) => println!("{plaintext}"),
                Err(e) => eprintln!("✗ Error decrypting: {e}"),
            },
            None => println!("Secret not found"),
        },

        Commands::Remove { name } => {
            if vault.remove_secret(&name) {
                match storage::save_vault_default(&vault, &password) {
                    Ok(_) => println!("✓ Secret '{name}' removed"),
                    Err(e) => eprintln!("✗ Error saving: {e}"),
                }
            } else {
                eprintln!("✗ Secret '{name}' not found");
            }
        }
    }
}
