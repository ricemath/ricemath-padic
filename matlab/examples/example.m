% Example calls through the C library. Copyright (c) 2026 Kevin J. Rice
x = ricemath.padic.from_rational(5, 1, 3, 4);
fprintf('from_rational val=%.12g unit=%.12g prec=%.12g\n', x.val, x.unit, x.prec);
y = ricemath.padic.add(x, x);
fprintf('add val=%.12g unit=%.12g prec=%.12g\n', y.val, y.unit, y.prec);
fprintf('valuation=%.12g\n', ricemath.padic.valuation(5, 125));
root = ricemath.padic.hensel_lift(7, [-2, 0, 1], 3, 2);
fprintf('hensel_lift val=%.12g unit=%.12g prec=%.12g\n', root.val, root.unit, root.prec);
gamma = ricemath.padic.morita_gamma(x);
fprintf('morita_gamma val=%.12g unit=%.12g prec=%.12g\n', ...
        gamma.val, gamma.unit, gamma.prec);
[result, err] = ricemath.padic.valuation(5, 0);
fprintf('error status=%.12g kind=%s reason=%s\n', err.status, err.kind_name, err.reason);
