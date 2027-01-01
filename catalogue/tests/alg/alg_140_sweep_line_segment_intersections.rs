use super::*;

#[test]
fn general_segment_intersection_predicate_handles_cases() {
    let a = Segment::new(0.0, 0.0, 4.0, 4.0);
    let b = Segment::new(0.0, 4.0, 4.0, 0.0);
    assert!(segments_intersect(&a, &b));
    let touch = Segment::new(4.0, 4.0, 6.0, 0.0);
    assert!(segments_intersect(&a, &touch));
    let parallel = Segment::new(0.0, 1.0, 4.0, 5.0);
    assert!(!segments_intersect(&a, &parallel));
    let disjoint = Segment::new(5.0, 0.0, 6.0, 0.0);
    assert!(!segments_intersect(&a, &disjoint));
    let collinear = Segment::new(2.0, 2.0, 8.0, 8.0);
    assert!(segments_intersect(&a, &collinear));
    assert!(segments_intersect(&collinear, &a));
}

#[test]
fn sweep_reports_orthogonal_crossings_and_endpoint_touches() {
    let segs = vec![
        Segment::new(0.0, 2.0, 10.0, 2.0),  // 0 horizontal
        Segment::new(5.0, 0.0, 5.0, 5.0),   // 1 vertical crosses 0
        Segment::new(10.0, 0.0, 10.0, 3.0), // 2 touches 0 at endpoint
        Segment::new(11.0, 0.0, 11.0, 5.0), // 3 misses 0
        Segment::new(0.0, 2.0, 4.0, 2.0),   // 4 another horizontal at y=2
    ];
    let pairs = orthogonal_intersections(&segs);
    assert_eq!(pairs, vec![(0, 1), (0, 2)]);
    assert_eq!(brute_intersections(&segs).len() >= 3, true);
}

#[test]
fn sweep_matches_brute_force_on_generated_orthogonal_segments() {
    let mut segs = Vec::new();
    let mut x = 3u64;
    for i in 0..30 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x1 = ((x >> 33) % 20) as f64;
        let y1 = ((x >> 21) % 20) as f64;
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let len = ((x >> 33) % 8) as f64 + 1.0;
        if i % 2 == 0 {
            segs.push(Segment::new(x1, y1, x1 + len, y1));
        } else {
            segs.push(Segment::new(x1, y1, x1, y1 + len));
        }
    }
    let sweep = orthogonal_intersections(&segs);
    let mut brute = Vec::new();
    for i in 0..segs.len() {
        for j in i + 1..segs.len() {
            let a_h = (segs[i].y1 - segs[i].y2).abs() < 1e-12;
            let b_h = (segs[j].y1 - segs[j].y2).abs() < 1e-12;
            let a_v = (segs[i].x1 - segs[i].x2).abs() < 1e-12;
            let b_v = (segs[j].x1 - segs[j].x2).abs() < 1e-12;
            if ((a_h && b_v) || (a_v && b_h)) && segments_intersect(&segs[i], &segs[j]) {
                brute.push((i, j));
            }
        }
    }
    brute.sort_unstable(); brute.dedup();
    assert_eq!(sweep, brute);
    assert!(sweep.len() > 5);
    assert!(orthogonal_intersections(&[]).is_empty());
}
