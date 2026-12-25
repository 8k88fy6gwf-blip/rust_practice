#[test]
fn temperature_round_trips() {
    let f = convert_temp(100.0, TempUnit::Celsius, TempUnit::Fahrenheit);
    assert!((f - 212.0).abs() < 1e-6);
    let k = convert_temp(0.0, TempUnit::Celsius, TempUnit::Kelvin);
    assert!((k - 273.15).abs() < 1e-6);
    let c = convert_temp(-40.0, TempUnit::Fahrenheit, TempUnit::Celsius);
    assert!((c - (-40.0)).abs() < 1e-6);
}

#[test]
fn distance_conversions() {
    let m = convert_distance(1.0, DistanceUnit::Kilometers, DistanceUnit::Meters);
    assert!((m - 1000.0).abs() < 1e-6);
    let mi = convert_distance(1609.344, DistanceUnit::Meters, DistanceUnit::Miles);
    assert!((mi - 1.0).abs() < 1e-6);
    let ft = convert_distance(1.0, DistanceUnit::Meters, DistanceUnit::Feet);
    assert!((ft - 3.280839895).abs() < 1e-5);
}

#[test]
fn base_conversions_and_errors() {
    assert_eq!(convert_base("255", Base::Decimal, Base::Hex).unwrap(), "ff");
    assert_eq!(convert_base("1010", Base::Binary, Base::Decimal).unwrap(), "10");
    assert_eq!(convert_base("ff", Base::Hex, Base::Octal).unwrap(), "377");
    assert_eq!(convert_base("0", Base::Decimal, Base::Binary).unwrap(), "0");
    assert!(matches!(
        convert_base("12", Base::Binary, Base::Decimal),
        Err(ConvertError::InvalidNumber(_))
    ));
}

#[test]
fn eval_command_dispatch() {
    assert_eq!(eval_command("100 c f").unwrap(), "212.00");
    assert_eq!(eval_command("FF hex dec").unwrap(), "255");
    assert_eq!(eval_command("2 km m").unwrap(), "2000.0000");
    assert_eq!(eval_command("bad"), Err(ConvertError::InvalidSyntax));
    assert!(matches!(
        eval_command("10 kg lb"),
        Err(ConvertError::UnknownUnit(_))
    ));
}
