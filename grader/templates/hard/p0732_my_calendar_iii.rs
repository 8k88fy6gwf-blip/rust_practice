//! 0732. My Calendar III (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0732_my_calendar_iii.rs` and run: python3 grader/grade.py grade --track hard --problem p0732_my_calendar_iii
pub struct MyCalendarThree {
    root: Node,
}
struct Node {
    max: i32,
    lazy: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}
impl Node {
    fn new() -> Self {
        todo!()
    }
    fn update(&mut self, left: i64, right: i64, ql: i64, qr: i64) {
        todo!()
    }
}
impl MyCalendarThree {
    pub fn new() -> Self {
        todo!()
    }
    pub fn book(&mut self, start: i32, end: i32) -> i32 {
        todo!()
    }
}
