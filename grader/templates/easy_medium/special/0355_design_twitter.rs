// Implement the public API below. Keep names/signatures. No hidden internal structure is required.
pub struct Twitter {
    /* add your fields */
}

impl Twitter {
    pub fn new() -> Self {
        todo!()
    }
    pub fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        todo!()
    }
    pub fn get_news_feed(&self, user_id: i32) -> Vec<i32> {
        todo!()
    }
    pub fn follow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
    pub fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
}
