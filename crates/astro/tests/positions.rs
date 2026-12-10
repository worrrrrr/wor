use astro::positions::{BirthData, julian_day, placements, sun_longitude};

#[test]
fn julian_day_matches_j2000_epoch() {
    assert!((julian_day(2000, 1, 1, 12.0) - 2_451_545.0).abs() < 1e-9);
}

#[test]
fn sun_is_in_capricorn_at_j2000() {
    let lon = sun_longitude(2_451_545.0).unwrap();
    assert!((lon - 280.46).abs() < 0.1, "sun longitude {lon}");
}

#[test]
fn placements_cover_all_bodies_in_range() {
    let data = BirthData {
        year: 2000,
        month: 1,
        day: 1,
        hour: 12,
        minute: 0,
        tz_offset: 0.0,
        latitude: 13.75,
        longitude: 100.5,
    };
    let list = placements(&data).unwrap();
    assert_eq!(list.len(), 10);
    for p in &list {
        assert!((0.0..360.0).contains(&p.longitude), "{} {}", p.body, p.longitude);
    }
}
