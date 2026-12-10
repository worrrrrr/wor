use astro::zodiac::{SunSign, ZodiacAnimal, animal_for_year, sun_sign};

#[test]
fn sun_sign_boundaries_are_correct() {
    assert_eq!(sun_sign(3, 21).unwrap(), SunSign::Aries);
    assert_eq!(sun_sign(3, 20).unwrap(), SunSign::Pisces);
    assert_eq!(sun_sign(1, 19).unwrap(), SunSign::Capricorn);
    assert_eq!(sun_sign(1, 20).unwrap(), SunSign::Aquarius);
    assert_eq!(sun_sign(12, 21).unwrap(), SunSign::Sagittarius);
    assert_eq!(sun_sign(12, 22).unwrap(), SunSign::Capricorn);
    assert_eq!(sun_sign(2, 29).unwrap(), SunSign::Pisces);
    assert!(sun_sign(4, 31).is_err());
    assert!(sun_sign(13, 1).is_err());
}

#[test]
fn chinese_year_animals_match_known_years() {
    assert_eq!(animal_for_year(2024).unwrap(), ZodiacAnimal::Dragon);
    assert_eq!(animal_for_year(2025).unwrap(), ZodiacAnimal::Snake);
    assert_eq!(animal_for_year(2000).unwrap(), ZodiacAnimal::Dragon);
    assert_eq!(animal_for_year(1990).unwrap(), ZodiacAnimal::Horse);
    assert!(animal_for_year(0).is_err());
}
