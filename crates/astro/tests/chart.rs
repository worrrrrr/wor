use astro::bazi::{four_pillars, year_pillar};
use astro::positions::BirthData;
use astro::vedic::placements_sidereal;
use astro::western::{chart, sign_name};

fn data() -> BirthData {
    BirthData {
        year: 2024,
        month: 6,
        day: 15,
        hour: 12,
        minute: 0,
        tz_offset: 7.0,
        latitude: 13.75,
        longitude: 100.5,
    }
}

#[test]
fn western_chart_places_planets_and_houses() {
    let chart = chart(&data()).unwrap();
    assert_eq!(chart.placements.len(), 10);
    assert!(chart.ascendant >= 0.0 && chart.ascendant < 360.0);
    assert_eq!(chart.houses.len(), 12);
    let sun = chart.placements.iter().find(|p| p.body == "Sun").unwrap();
    assert_eq!(sign_name(sun.longitude), "Gemini");
}

#[test]
fn vedic_and_bazi_views_are_consistent() {
    let sidereal = placements_sidereal(&data()).unwrap();
    assert_eq!(sidereal.len(), 10);
    assert!(sidereal.iter().all(|p| p.pada >= 1 && p.pada <= 4));

    let pillars = four_pillars(&data()).unwrap();
    assert_eq!(pillars[0], year_pillar(2024).unwrap());
    assert_eq!(pillars[0].stem, "甲");
    assert_eq!(pillars[0].branch, "辰");
    assert_eq!(pillars[1].stem, "庚");
    assert_eq!(pillars[1].branch, "午");
}

#[test]
fn year_pillar_matches_known_years() {
    assert_eq!(year_pillar(2024).unwrap().stem, "甲");
    assert_eq!(year_pillar(2024).unwrap().branch, "辰");
    assert_eq!(year_pillar(2025).unwrap().stem, "乙");
    assert_eq!(year_pillar(2025).unwrap().branch, "巳");
}
