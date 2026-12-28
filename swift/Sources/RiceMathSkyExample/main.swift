import RiceMathSky

do {
    let jd = try julianDay(year: 2000, month: 1, day: 1.5)
    let sun = try sunPosition(jdTt: jd)
    print("Julian day: \(jd)")
    print("Sun distance (au): \(sun.distance)")
    _ = try julianDay(year: 2000, month: 13, day: 1.0)
} catch let error as SkyError {
    print("Error: \(error.kindName) in \(error.field)")
}
