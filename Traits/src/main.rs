use std::{fmt::format, io::SeekFrom};

trait Summary {
    fn get_author(&self) -> &str;

    fn summarize(&self) -> String {
        let result = format!("Read more from {}...", self.get_author());

        result
    }
}

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        let content = format!("Tweet by {}: {}", self.username, self.content);
        content
    }

    fn get_author(&self) -> &str {
        &self.username.as_str()
    }
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        let content = format!("News by {}: {}", self.author, self.content);
        content
    }

    fn get_author(&self) -> &str {
        self.author.as_str()
    }
}

fn main() {
    println!("Hello, world!");

    let tweet = Tweet {
        username: String::from("nikhilharshedev"),
        content: String::from("That there is an amazing rust series launched"),
        reply: false,
        retweet: false,
    };

    let other_tweet = Tweet {
        username: String::from("randomeuser"),
        content: String::from("That there is an amazing rust series launched"),
        reply: false,
        retweet: false,
    };

    let news_article = NewsArticle {
        author: String::from("Nikhil Harshe"),
        content: String::from("A new rust series is lanched"),
        headline: String::from("Now everyone can be a rust dev"),
        location: String::from("Nagpur"),
    };

    news_aggregator(&tweet);
    news_aggregator(&news_article);

    mixup_news(&tweet, &other_tweet);

    mixup_news(&tweet, &news_article);
    
}

fn news_aggregator(source: &impl Summary) {
    println!("There is a new news in market");
    println!("{}", source.summarize())
}

// fn mixup_news<T: Summary>(primary: &T, other: &T) {
//     println!("{} and {}", primary.summarize(), other.summarize());
// }

fn mixup_news(primary: &impl Summary, other: &impl Summary) {
    println!("{} and {}", primary.summarize(), other.summarize());
}
