import RiceMathPadic

do {
    print("valuation: \(try Padic.valuation(p: 5, n: 250))")
    let x = try Padic.fromRational(p: 5, num: 1, den: 3, prec: 4)
    print("digits: \(try Padic.digits(x))")
    print("fraction: \(try Padic.toRational(x))")
} catch {
    print("error: \(error)")
}
