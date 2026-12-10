use std::env;

use anyhow::{Result, bail};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("astrox sun <month> <day> | astrox animal <year>");
        return Ok(());
    }
    match args[0].as_str() {
        "sun" => {
            let sign = astro::zodiac::sun_sign(args[1].parse()?, args[2].parse()?)?;
            println!("{} ({})", sign.name_th(), sign.name_en());
        }
        "animal" => {
            let animal = astro::zodiac::animal_for_year(args[1].parse()?)?;
            println!("{} ({})", animal.name_th(), animal.name_en());
        }
        "chart" => {
            let data = astro::positions::BirthData::parse(
                &args[1],
                &args[2],
                args[3].parse()?,
                args[4].parse()?,
                args[5].parse()?,
            )?;
            println!("{}", astro::western::report(&data)?);
            println!("{}", astro::vedic::report(&data)?);
            println!("{}", astro::bazi::report(&data)?);
        }
        "bazi" => {
            let data = astro::positions::BirthData::parse(&args[1], &args[2], args[3].parse()?, 0.0, 0.0)?;
            println!("{}", astro::bazi::report(&data)?);
        }
        other => bail!("unknown command '{other}'; run astrox with no arguments for usage"),
    }
    Ok(())
}
