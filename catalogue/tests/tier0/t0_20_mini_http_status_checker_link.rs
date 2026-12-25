#[test]
fn parses_http_urls_with_defaults_and_ports() {
    assert_eq!(
        parse_http_url("http://example.com").unwrap(),
        ParsedUrl {
            host: "example.com".into(),
            port: 80,
            path: "/".into(),
        }
    );
    assert_eq!(
        parse_http_url("http://127.0.0.1:8080/health").unwrap(),
        ParsedUrl {
            host: "127.0.0.1".into(),
            port: 8080,
            path: "/health".into(),
        }
    );
    assert!(parse_http_url("https://example.com").is_err());
    assert!(parse_http_url("http://example.com:abc/").is_err());
}

#[test]
fn parses_status_lines_and_classifies_dead_links() {
    let ok = parse_status_line("HTTP/1.1 200 OK\r\n").unwrap();
    assert_eq!(ok.code, 200);
    assert_eq!(ok.reason, "OK");
    assert!(!is_dead_status(ok.code));

    let not_found = parse_status_line("HTTP/1.0 404 Not Found").unwrap();
    assert_eq!(not_found.code, 404);
    assert!(is_dead_status(not_found.code));
    assert!(parse_status_line("GARBAGE 200 OK").is_err());
}

#[test]
fn checks_live_local_tcp_listener() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut req_line = String::new();
        BufReader::new(&stream).read_line(&mut req_line).unwrap();
        assert!(req_line.starts_with("HEAD /ping HTTP/1.0"));
        stream
            .write_all(b"HTTP/1.0 200 OK\r\nContent-Length: 0\r\n\r\n")
            .unwrap();
    });

    let url = ParsedUrl {
        host: "127.0.0.1".into(),
        port,
        path: "/ping".into(),
    };
    let status = check_http_status(&url, Duration::from_secs(2)).unwrap();
    assert_eq!(status.code, 200);
    assert_eq!(status.reason, "OK");
    handle.join().unwrap();
}
