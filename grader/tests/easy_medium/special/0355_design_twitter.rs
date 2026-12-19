#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {

        let mut tw = Twitter::new();
        tw.post_tweet(1, 5);
        tw.post_tweet(1, 3);
        tw.follow(1, 2);
        tw.post_tweet(2, 6);
        assert_eq!(tw.get_news_feed(1), vec![6, 3, 5]);
        tw.unfollow(1, 2);
        assert_eq!(tw.get_news_feed(1), vec![3, 5]);
    }
}
