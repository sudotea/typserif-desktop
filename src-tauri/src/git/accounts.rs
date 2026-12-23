use serde::{Deserialize, Serialize};

use super::remote::Provider;
use super::repo_url::RepoUrl;
use crate::db::Store;

pub const ACCOUNTS_SETTING: &str = "git_accounts";
const OLD_ACCOUNT_SETTING: &str = "github";
const GITHUB_SERVER: &str = "https://github.com";

#[derive(Serialize, Deserialize, Clone)]
pub struct GitAccount {
    pub provider: Provider,
    pub server: String,
    pub username: String,
    pub token: String,
}

#[derive(Serialize)]
pub struct AccountView {
    pub provider: Provider,
    pub server: String,
    pub username: String,
}

#[derive(Deserialize)]
struct OldAccount {
    username: String,
    token: String,
}

impl GitAccount {
    pub fn matches(&self, provider: Provider, url: &RepoUrl) -> bool {
        self.provider == provider && RepoUrl::parse_server(&self.server).is_ok_and(|server| server.is_same_server(url))
    }

    fn secret_name(&self) -> String {
        format!("git-account:{}:{}", self.provider.as_str(), self.server)
    }

    pub fn view(&self) -> AccountView {
        AccountView { provider: self.provider, server: self.server.clone(), username: self.username.clone() }
    }
}

impl Store {
    pub fn git_accounts(&self) -> Result<Vec<GitAccount>, String> {
        if let Some(saved) = self.setting(ACCOUNTS_SETTING)? {
            let mut accounts: Vec<GitAccount> = serde_json::from_str(&saved).unwrap_or_default();
            for account in &mut accounts {
                account.token = self.secrets().reveal(std::mem::take(&mut account.token));
            }
            return Ok(accounts);
        }
        let old_account = self.setting(OLD_ACCOUNT_SETTING)?;
        Ok(old_account
            .and_then(|saved| serde_json::from_str::<OldAccount>(&saved).ok())
            .map(|old| GitAccount {
                provider: Provider::Github,
                server: GITHUB_SERVER.to_string(),
                username: old.username,
                token: old.token,
            })
            .into_iter()
            .collect())
    }

    pub fn save_git_accounts(&self, accounts: &[GitAccount]) -> Result<(), String> {
        let mut stored = accounts.to_vec();
        for account in &mut stored {
            account.token = self.secrets().protect(&account.secret_name(), &account.token);
        }
        let content = serde_json::to_string(&stored).map_err(|error| error.to_string())?;
        self.save_setting(ACCOUNTS_SETTING, &content)?;
        self.forget_setting(OLD_ACCOUNT_SETTING)
    }

    pub fn add_git_account(&self, account: GitAccount) -> Result<(), String> {
        let mut accounts = self.git_accounts()?;
        accounts.retain(|saved| saved.provider != account.provider || saved.server != account.server);
        accounts.push(account);
        self.save_git_accounts(&accounts)
    }

    pub fn remove_git_account(&self, provider: Provider, server: &str) -> Result<(), String> {
        let mut accounts = self.git_accounts()?;
        accounts.retain(|saved| {
            let is_kept = saved.provider != provider || saved.server != server;
            if !is_kept {
                self.secrets().forget_name(&saved.secret_name());
            }
            is_kept
        });
        self.save_git_accounts(&accounts)
    }
}
