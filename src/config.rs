use std::env;

pub struct AdminSeed {
    pub username: String,
    pub name: String,
    pub password: String,
}

pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
    pub admin: Option<AdminSeed>,
}

fn required(key: &str) -> Result<String, String> {
    match env::var(key) {
        Ok(v) if !v.trim().is_empty() => Ok(v),
        _ => Err(format!("Variabel lingkungan {key} wajib diisi.")),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let jwt_secret = required("JWT_SECRET")?;
        if jwt_secret.len() < 32 {
            return Err("JWT_SECRET minimal 32 karakter.".into());
        }

        let port = match env::var("PORT") {
            Ok(v) => v.parse().map_err(|_| "PORT harus berupa angka.".to_string())?,
            Err(_) => 4000,
        };

        let cors_origins = env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000,http://localhost:3001,http://localhost:3002".into())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let admin = match (env::var("ADMIN_USERNAME"), env::var("ADMIN_PASSWORD")) {
            (Ok(username), Ok(password)) if !username.trim().is_empty() && !password.is_empty() => {
                if password.len() < 8 || password.chars().count() > crate::auth::model::MAX_PASSWORD {
                    return Err(format!(
                        "ADMIN_PASSWORD harus 8-{} karakter.",
                        crate::auth::model::MAX_PASSWORD
                    ));
                }
                if username.trim().chars().count() > crate::auth::model::MAX_USERNAME {
                    return Err(format!(
                        "ADMIN_USERNAME maksimal {} karakter.",
                        crate::auth::model::MAX_USERNAME
                    ));
                }
                Some(AdminSeed {
                    name: env::var("ADMIN_NAME").unwrap_or_else(|_| "Admin".into()),
                    username: username.trim().to_string(),
                    password,
                })
            }
            _ => None,
        };

        Ok(Self {
            database_url: required("DATABASE_URL")?,
            jwt_secret,
            port,
            cors_origins,
            admin,
        })
    }
}
