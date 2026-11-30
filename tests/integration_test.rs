use logpulse::analyzer::analyze_log_bytes;
use logpulse::parser::parse_log_line;

#[test]
fn integration_rejects_malformed_common_lines_and_normalizes_json_aliases() {
    assert!(parse_log_line("").is_none());
    assert!(parse_log_line(r#"foo "GET /ok HTTP/1.1" not_a_status 100"#).is_none());
    assert!(parse_log_line(r#"10.0.0.1 - - [ts] "GET /ok HTTP/1.1" 999 100"#).is_none());

    let alias_json = r#"{"status_code": 202, "response_time": 12.5, "uri": "/v2/jobs", "client_ip": "10.1.1.5", "bytes_sent": 256}"#;
    let rec = parse_log_line(alias_json).expect("alias JSON should parse");
    assert_eq!(rec.status, 202);
    assert_eq!(rec.latency_ms, 12.5);
    assert_eq!(rec.path, "/v2/jobs");
    assert_eq!(rec.ip, "10.1.1.5");
    assert_eq!(rec.bytes, 256);
}

#[test]
fn integration_deterministic_tie_breaking_and_zero_topk() {
    let logs = concat!(
        r#"{"status": 200, "latency_ms": 5.0, "path": "/z", "ip": "10.0.0.2", "bytes": 10}"#, "\n",
        r#"{"status": 200, "latency_ms": 15.0, "path": "/a", "ip": "10.0.0.1", "bytes": 20}"#, "\n",
        r#"malformed "not valid" nope 1 2 3"#, "\n"
    );
    let report = analyze_log_bytes(logs.as_bytes(), 2);
    assert_eq!(report.total_requests, 2);
    assert_eq!(report.top_paths, vec![("/a".to_string(), 1), ("/z".to_string(), 1)]);
    assert_eq!(report.top_ips, vec![("10.0.0.1".to_string(), 1), ("10.0.0.2".to_string(), 1)]);

    let zero_k = analyze_log_bytes(logs.as_bytes(), 0);
    assert!(zero_k.top_paths.is_empty());
    assert!(zero_k.top_ips.is_empty());
}
