use std::{collections::HashMap, io};

use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Repo {
    id: i32,
    name: String,
    url: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct User {
    id: i32,
    login: String,
    display_login: String,
    gravatar_id: String,
    url: String,
    avatar_url: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Entry {
    id: String,
    #[serde(alias = "type")]
    event_type: String,
    public: bool,
    created_at: String,
    repo: Repo,
    actor: User,

    #[serde(flatten)]
    payload: HashMap<String, serde_json::Value>,
}

impl Entry {
    fn display(&self) {
        println!("----------------------------------------------------------------------");
        match self.event_type.as_str() {
            "WatchEvent" => {
                println!("Repository watched: {}", self.repo.name);
            }
            "CommitCommentEvent" => {
                println!("Commit comment: {}", self.repo.name);
                println!(
                    "{}",
                    self.payload.get("payload").unwrap().get("comment").unwrap()
                );
            }
            "CreateEvent" => {
                println!(
                    "Created {}: {}",
                    self.payload
                        .get("payload")
                        .unwrap()
                        .get("ref_type")
                        .unwrap(),
                    self.repo.name
                );
                println!(
                    "{}",
                    self.payload
                        .get("payload")
                        .unwrap()
                        .get("full_ref")
                        .unwrap()
                );
            }
            "DeleteEvent" => {
                println!(
                    "Deleted {}: {}",
                    self.payload.get("ref_type").unwrap(),
                    self.repo.name
                );
                println!(
                    "{}",
                    self.payload
                        .get("payload")
                        .unwrap()
                        .get("full_ref")
                        .unwrap()
                );
            }
            "DiscussionEvent" => {
                println!("Created discussion: {}", self.repo.name);
            }
            "ForkEvent" => {
                println!("Forked: {}", self.repo.name);
            }
            "GollumEvent" => {
                println!("Wiki page created: {}", self.repo.name);
            }
            "IssueCommentEvent" => {
                println!("Issue/PR comment on: {}", self.repo.name);
                println!(
                    "{}",
                    self.payload
                        .get("payload")
                        .unwrap()
                        .get("comment")
                        .unwrap()
                        .get("body")
                        .unwrap()
                );
            }
            "IssuesEvent" => {
                println!(
                    "Issue {} on: {}",
                    self.payload.get("payload").unwrap().get("action").unwrap(),
                    self.repo.name
                );
            }
            "MemberEvent" => {
                println!(
                    "Member {} on: {}",
                    self.payload.get("payload").unwrap().get("action").unwrap(),
                    self.repo.name
                )
            }
            "PublicEvent" => {
                println!("Repo {} made public!", self.repo.name)
            }
            "PullRequestEvent" => {
                println!(
                    "Pull request nr. {} {} on: {}\n",
                    self.payload.get("payload").unwrap().get("number").unwrap(),
                    self.payload.get("payload").unwrap().get("action").unwrap(),
                    self.repo.name
                );
                println!(
                    "{} state: {}",
                    self.payload
                        .get("payload")
                        .unwrap()
                        .get("pull_request")
                        .unwrap()
                        .get("title")
                        .unwrap(),
                    self.payload
                        .get("payload")
                        .unwrap()
                        .get("pull_request")
                        .unwrap()
                        .get("state")
                        .unwrap()
                );
                println!(
                    "{}",
                    self.payload
                        .get("payload")
                        .unwrap()
                        .get("pull_request")
                        .unwrap()
                        .get("body")
                        .unwrap()
                )
            }
            "PushEvent" => {
                println!("Commit pushed to: {}", self.repo.name);
                println!(
                    "Push id: {}",
                    self.payload.get("payload").unwrap().get("push_id").unwrap()
                );
            }
            _ => {}
        };
        println!("----------------------------------------------------------------------\n");
    }
}

// fn download_img(res: &Vec<RawEntry>) {
//     let mut file_image = std::fs::File::create("avatar.png").unwrap();
//     let image_resp = reqwest::blocking::get(&res.get(0).unwrap().actor.avatar_url)
//         .unwrap()
//         .copy_to(&mut file_image)
//         .unwrap();
// }

#[tokio::main]
async fn main() {
    let mut res: Vec<Entry>;
    loop {
        let mut username = String::new();
        println!("Valid Github username: ");
        io::stdin().read_line(&mut username).unwrap();
        if username.len() == 1 {
            continue;
        }
        if let Ok(json_to_parse) = reqwest::Client::new()
            .get(format!(
                "https://api.github.com/users/{}/events",
                username.to_lowercase()
            ))
            .header(USER_AGENT, "Nskubix")
            .send()
            .await
            && let Ok(japd) = json_to_parse.json().await
        {
            res = japd;
            if res.is_empty() {
                continue;
            }
            break;
        }
    }
    println!();
    for (i, entry) in res.iter().enumerate() {
        println!("{}", i + 1);
        entry.display();
    }
    // println!("{:#?}", res);
    // download_img(&res);
}
