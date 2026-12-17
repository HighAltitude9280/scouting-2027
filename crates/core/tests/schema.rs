#[test]
fn the_rust_schema_is_the_same_file_as_the_typescript_app() {
    assert_eq!(scouting_core::schema::SCHEMA_JSON, include_str!("../../../src/domain/esquema.json"));
}

#[test]
fn iso_timestamps_match_javascript() {
    use scouting_core::records::iso_from_ms;
    assert_eq!(iso_from_ms(0.0), "1970-01-01T00:00:00.000Z");
    assert_eq!(iso_from_ms(1797604800123.0), "2026-12-18T14:40:00.123Z");
    assert_eq!(iso_from_ms(951_782_400_000.0), "2000-02-29T00:00:00.000Z");
}
