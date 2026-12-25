#[test]
fn identity_kernel_preserves_image() {
    let mut img = Image::new(4, 3);
    for y in 0..3 {
        for x in 0..4 {
            img.set(x, y, (y * 40 + x * 10) as u8);
        }
    }
    let id = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]];
    assert_eq!(img.convolve_3x3(id, 1.0), img);
}

#[test]
fn box_blur_averages_neighbors() {
    let mut img = Image::new(3, 3);
    img.set(1, 1, 90);
    let blurred = img.box_blur();
    assert_eq!(blurred.get_clamped(1, 1), 10);
    assert_eq!(blurred.get_clamped(0, 0), 10);
}

#[test]
fn sobel_detects_vertical_edge_and_ignores_flat_region() {
    let flat = Image { width: 5, height: 5, data: vec![128; 25] };
    assert!(flat.sobel_edges().data.iter().all(|&p| p == 0));

    let mut edge = Image::new(5, 5);
    for y in 0..5 {
        for x in 3..5 {
            edge.set(x, y, 255);
        }
    }
    let out = edge.sobel_edges();
    assert_eq!(out.get_clamped(2, 2), 255);
    assert_eq!(out.get_clamped(0, 2), 0);
}

#[test]
fn empty_image_does_not_panic() {
    let empty = Image::new(0, 0);
    assert_eq!(empty.get_clamped(-1, -1), 0);
    assert_eq!(empty.box_blur().data.len(), 0);
}
