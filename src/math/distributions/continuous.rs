use super::Distribution;
use crate::ffi;

define_distribution! {
    /// Arcsine distribution on the interval `[a, b]`.
    ///
    /// Corresponds to `boost::math::arcsine_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/arcsine_dist.html>
    Arcsine { /// Lower bound.
              a,
              /// Upper bound.
              b }
    ffi: arcsine
}

define_distribution! {
    /// Beta distribution with shape parameters `alpha` and `beta`.
    ///
    /// Corresponds to `boost::math::beta_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/beta_dist.html>
    BetaDist { /// First shape parameter (alpha > 0).
               alpha,
               /// Second shape parameter (beta > 0).
               beta }
    ffi: beta
}

define_distribution! {
    /// Cauchy (Lorentz) distribution with `location` and `scale` parameters.
    ///
    /// The Cauchy distribution has no defined moments: [`mean`](Distribution::mean),
    /// [`variance`](Distribution::variance), [`standard_deviation`](Distribution::standard_deviation),
    /// [`skewness`](Distribution::skewness), [`kurtosis`](Distribution::kurtosis), and
    /// [`kurtosis_excess`](Distribution::kurtosis_excess) all return [`f64::NAN`].
    /// Use [`median`](Distribution::median) and [`mode`](Distribution::mode) (both equal to
    /// `location`) for measures of central tendency.
    ///
    /// Corresponds to `boost::math::cauchy_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/cauchy_dist.html>
    Cauchy { /// Location parameter.
             location,
             /// Scale parameter (scale > 0).
             scale }
    ffi: cauchy
}

define_distribution! {
    /// Chi-squared distribution with `df` degrees of freedom.
    ///
    /// Corresponds to `boost::math::chi_squared_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/chi_squared_dist.html>
    ChiSquared { /// Degrees of freedom.
                 df }
    ffi: chi_squared
}

define_distribution! {
    /// Exponential distribution with rate parameter `lambda`.
    ///
    /// Corresponds to `boost::math::exponential_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/exp_dist.html>
    Exponential { /// Rate parameter (lambda > 0).
                  lambda }
    ffi: exponential
}

define_distribution! {
    /// Extreme value (Gumbel type I) distribution with `location` and `scale` parameters.
    ///
    /// Corresponds to `boost::math::extreme_value_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/extreme_dist.html>
    ExtremeValue { /// Location parameter.
                   location,
                   /// Scale parameter (scale > 0).
                   scale }
    ffi: extreme_value
}

define_distribution! {
    /// Fisher F-distribution with `df1` and `df2` degrees of freedom.
    ///
    /// Corresponds to `boost::math::fisher_f_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/f_dist.html>
    FisherF { /// First degrees of freedom.
              df1,
              /// Second degrees of freedom.
              df2 }
    ffi: fisher_f
}

define_distribution! {
    /// Gamma distribution with `shape` and `scale` parameters.
    ///
    /// Named `GammaDist` to avoid conflict with the gamma special function.
    ///
    /// Corresponds to `boost::math::gamma_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/gamma_dist.html>
    GammaDist { /// Shape parameter (shape > 0).
                shape,
                /// Scale parameter (scale > 0).
                scale }
    ffi: gamma
}

define_distribution! {
    /// Inverse chi-squared distribution with `df` degrees of freedom.
    ///
    /// Corresponds to `boost::math::inverse_chi_squared_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/inverse_chi_squared_dist.html>
    InverseChiSquared { /// Degrees of freedom.
                        df }
    ffi: inverse_chi_squared
}

define_distribution! {
    /// Inverse gamma distribution with `shape` and `scale` parameters.
    ///
    /// Corresponds to `boost::math::inverse_gamma_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/inverse_gamma_dist.html>
    InverseGamma { /// Shape parameter (shape > 0).
                   shape,
                   /// Scale parameter (scale > 0).
                   scale }
    ffi: inverse_gamma
}

define_distribution! {
    /// Inverse Gaussian (Wald) distribution with `mean` and `scale` parameters.
    ///
    /// Corresponds to `boost::math::inverse_gaussian_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/inverse_gaussian_dist.html>
    InverseGaussian { /// Mean parameter (mean > 0).
                      mean,
                      /// Scale (shape) parameter (scale > 0).
                      scale }
    ffi: inverse_gaussian
}

define_distribution! {
    /// Kolmogorov-Smirnov distribution with sample size `n`.
    ///
    /// Corresponds to `boost::math::kolmogorov_smirnov_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/kolmogorov_smirnov_dist.html>
    KolmogorovSmirnov { /// Sample size.
                        n: u32 }
    ffi: kolmogorov_smirnov
}

define_distribution! {
    /// Laplace (double exponential) distribution with `location` and `scale` parameters.
    ///
    /// Corresponds to `boost::math::laplace_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/laplace_dist.html>
    Laplace { /// Location parameter.
              location,
              /// Scale parameter (scale > 0).
              scale }
    ffi: laplace
}

define_distribution! {
    /// Logistic distribution with `location` and `scale` parameters.
    ///
    /// Corresponds to `boost::math::logistic_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/logistic_dist.html>
    Logistic { /// Location parameter.
               location,
               /// Scale parameter (scale > 0).
               scale }
    ffi: logistic
}

define_distribution! {
    /// Log-normal distribution with `location` and `scale` parameters.
    ///
    /// Corresponds to `boost::math::lognormal_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/lognormal_dist.html>
    Lognormal { /// Location parameter (mean of log).
                location,
                /// Scale parameter (std dev of log, scale > 0).
                scale }
    ffi: lognormal
}

define_distribution! {
    /// Normal (Gaussian) distribution with `location` (mean) and `scale` (standard deviation).
    ///
    /// Corresponds to `boost::math::normal_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/normal_dist.html>
    Normal { /// Location parameter (mean).
             location,
             /// Scale parameter (standard deviation, scale > 0).
             scale }
    ffi: normal
}

define_distribution! {
    /// Pareto distribution with `scale` and `shape` parameters.
    ///
    /// Corresponds to `boost::math::pareto_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/pareto.html>
    Pareto { /// Scale parameter (scale > 0).
             scale,
             /// Shape parameter (shape > 0).
             shape }
    ffi: pareto
}

define_distribution! {
    /// Rayleigh distribution with scale parameter `sigma`.
    ///
    /// Corresponds to `boost::math::rayleigh_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/rayleigh.html>
    Rayleigh { /// Scale parameter (sigma > 0).
               sigma }
    ffi: rayleigh
}

define_distribution! {
    /// Skew normal distribution with `location`, `scale`, and `shape` parameters.
    ///
    /// Corresponds to `boost::math::skew_normal_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/skew_normal_dist.html>
    SkewNormal { /// Location parameter.
                 location,
                 /// Scale parameter (scale > 0).
                 scale,
                 /// Shape (skewness) parameter.
                 shape }
    ffi: skew_normal
}

define_distribution! {
    /// Student's t-distribution with `df` degrees of freedom.
    ///
    /// Corresponds to `boost::math::students_t_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/students_t_dist.html>
    StudentsT { /// Degrees of freedom.
                df }
    ffi: students_t
}

define_distribution! {
    /// Triangular distribution on `[lower, upper]` with given `mode`.
    ///
    /// Corresponds to `boost::math::triangular_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/triangular_dist.html>
    Triangular { /// Lower bound.
                 lower,
                 /// Mode (peak).
                 mode,
                 /// Upper bound.
                 upper }
    ffi: triangular
}

define_distribution! {
    /// Continuous uniform distribution on the interval `[lower, upper]`.
    ///
    /// Corresponds to `boost::math::uniform_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/uniform_dist.html>
    Uniform { /// Lower bound.
              lower,
              /// Upper bound.
              upper }
    ffi: uniform
}

define_distribution! {
    /// Weibull distribution with `shape` and `scale` parameters.
    ///
    /// Corresponds to `boost::math::weibull_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/weibull_dist.html>
    Weibull { /// Shape parameter (shape > 0).
              shape,
              /// Scale parameter (scale > 0).
              scale }
    ffi: weibull
}

define_distribution! {
    /// Non-central beta distribution with shape parameters `alpha`, `beta` and
    /// non-centrality parameter `lambda`.
    ///
    /// [`skewness`](Distribution::skewness), [`kurtosis`](Distribution::kurtosis), and
    /// [`kurtosis_excess`](Distribution::kurtosis_excess) are not implemented in Boost
    /// for this distribution and return [`f64::NAN`].
    ///
    /// Corresponds to `boost::math::non_central_beta_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/nc_beta_dist.html>
    NonCentralBeta { /// First shape parameter (alpha > 0).
                     alpha,
                     /// Second shape parameter (beta > 0).
                     beta,
                     /// Non-centrality parameter (lambda >= 0).
                     lambda }
    ffi: non_central_beta
}

define_distribution! {
    /// Non-central chi-squared distribution with `df` degrees of freedom and
    /// non-centrality parameter `lambda`.
    ///
    /// Corresponds to `boost::math::non_central_chi_squared_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/nc_chi_squared_dist.html>
    NonCentralChiSquared { /// Degrees of freedom.
                           df,
                           /// Non-centrality parameter (lambda >= 0).
                           lambda }
    ffi: non_central_chi_squared
}

define_distribution! {
    /// Non-central F-distribution with `df1`, `df2` degrees of freedom and
    /// non-centrality parameter `lambda`.
    ///
    /// Corresponds to `boost::math::non_central_f_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/nc_f_dist.html>
    NonCentralF { /// First degrees of freedom.
                  df1,
                  /// Second degrees of freedom.
                  df2,
                  /// Non-centrality parameter (lambda >= 0).
                  lambda }
    ffi: non_central_f
}

define_distribution! {
    /// Non-central t-distribution with `df` degrees of freedom and non-centrality
    /// parameter `delta`.
    ///
    /// Corresponds to `boost::math::non_central_t_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/nc_t_dist.html>
    NonCentralT { /// Degrees of freedom.
                  df,
                  /// Non-centrality parameter.
                  delta }
    ffi: non_central_t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::constants;
    use crate::math::distributions::Distribution;
    use core::f64::consts;

    const EPS: f64 = 1e-15;

    /// Asserts that `d` and `expected` describe the same distribution
    fn assert_same_distribution(d: &impl Distribution, expected: &impl Distribution, xs: &[f64]) {
        for &x in xs {
            assert_relative_eq!(d.pdf(x), expected.pdf(x), epsilon = EPS);
            assert_relative_eq!(d.cdf(x), expected.cdf(x), epsilon = EPS);
            assert_relative_eq!(d.cdf_c(x), expected.cdf_c(x), epsilon = EPS);
        }
        for p in [0.01, 0.25, 0.5, 0.75, 0.99] {
            assert_relative_eq!(d.quantile(p), expected.quantile(p), epsilon = EPS);
            assert_relative_eq!(d.quantile_c(p), expected.quantile_c(p), epsilon = EPS);
        }
        assert_relative_eq!(d.mean(), expected.mean(), epsilon = EPS);
        assert_relative_eq!(d.variance(), expected.variance(), epsilon = EPS);
        assert_relative_eq!(d.median(), expected.median(), epsilon = EPS);
    }

    #[test]
    fn test_normal() {
        let d = Normal::new(0.0, 1.0).unwrap();
        assert_relative_eq!(d.mean(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.variance(), 1.0, epsilon = EPS);
        assert_relative_eq!(d.skewness(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.kurtosis_excess(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.median(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 0.0, epsilon = EPS);
        // pdf(0) = 1/sqrt(2*pi)
        assert_relative_eq!(d.pdf(0.0), 1.0 / (2.0 * consts::PI).sqrt(), epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf(1.0), 0.8413447460685429, epsilon = EPS);
        assert_relative_eq!(d.quantile(0.975), 1.959963984540054, epsilon = EPS);
        // cdf_c(x) = 1 - cdf(x)
        assert_relative_eq!(d.cdf_c(0.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(1.0), 1.0 - 0.8413447460685429, epsilon = EPS);
        // quantile_c is inverse of cdf_c
        assert_relative_eq!(d.quantile_c(0.025), 1.959963984540054, epsilon = EPS);
        assert_relative_eq!(d.quantile_c(0.5), 0.0, epsilon = EPS);
        // limits at -inf and +inf
        assert_eq!(d.pdf(f64::NEG_INFINITY), 0.0);
        assert_eq!(d.pdf(f64::INFINITY), 0.0);
        assert_eq!(d.cdf(f64::NEG_INFINITY), 0.0);
        assert_eq!(d.cdf(f64::INFINITY), 1.0);
        assert_eq!(d.cdf_c(f64::NEG_INFINITY), 1.0);
        assert_eq!(d.cdf_c(f64::INFINITY), 0.0);
        assert_eq!(d.quantile(0.0), f64::NEG_INFINITY);
        assert_eq!(d.quantile(1.0), f64::INFINITY);
        assert_eq!(d.quantile_c(0.0), f64::INFINITY);
        assert_eq!(d.quantile_c(1.0), f64::NEG_INFINITY);

        // Non-standard normal
        let d2 = Normal::new(5.0, 2.0).unwrap();
        assert_relative_eq!(d2.mean(), 5.0, epsilon = EPS);
        assert_relative_eq!(d2.standard_deviation(), 2.0, epsilon = EPS);
    }

    #[test]
    fn test_students_t() {
        let d = StudentsT::new(10.0).unwrap();
        assert_relative_eq!(d.mean(), 0.0, epsilon = EPS);
        // variance = df / (df - 2) = 10/8
        assert_relative_eq!(d.variance(), 1.25, epsilon = EPS);
        assert_relative_eq!(d.skewness(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.median(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 0.5, epsilon = EPS);
        // kurtosis_excess = 6 / (df - 4)
        assert_relative_eq!(d.kurtosis_excess(), 1.0, epsilon = EPS);
    }

    #[test]
    fn test_chi_squared() {
        let d = ChiSquared::new(5.0).unwrap();
        assert_relative_eq!(d.mean(), 5.0, epsilon = EPS);
        assert_relative_eq!(d.variance(), 10.0, epsilon = EPS);
        // skewness = sqrt(8/df)
        assert_relative_eq!(d.skewness(), (8.0 / 5.0_f64).sqrt(), epsilon = EPS);
        assert_relative_eq!(d.mode(), 3.0, epsilon = EPS);
        // kurtosis_excess = 12/df
        assert_relative_eq!(d.kurtosis_excess(), 2.4, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 1.0, epsilon = EPS);
    }

    #[test]
    fn test_exponential() {
        let d = Exponential::new(2.0).unwrap();
        // mean = 1/lambda
        assert_relative_eq!(d.mean(), 0.5, epsilon = EPS);
        // variance = 1/lambda^2
        assert_relative_eq!(d.variance(), 0.25, epsilon = EPS);
        assert_relative_eq!(d.skewness(), 2.0, epsilon = EPS);
        assert_relative_eq!(d.kurtosis_excess(), 6.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 0.0, epsilon = EPS);
        // median = ln(2)/lambda
        assert_relative_eq!(d.median(), consts::LN_2 / 2.0, epsilon = EPS);
        // cdf(x) = 1 - exp(-lambda*x)
        assert_relative_eq!(d.cdf(1.0), 1.0 - (-2.0_f64).exp(), epsilon = EPS);
        // cdf_c(x) = exp(-lambda*x)
        assert_relative_eq!(d.cdf_c(1.0), (-2.0_f64).exp(), epsilon = EPS);
        // pdf(x) = lambda * exp(-lambda*x)
        assert_relative_eq!(d.pdf(0.5), 2.0 * constants::EXP_MINUS_ONE, epsilon = EPS);
        // quantile_c(q) = -ln(q) / lambda
        assert_relative_eq!(d.quantile_c(0.5), consts::LN_2 / 2.0, epsilon = EPS);
    }

    #[test]
    fn test_gamma_dist() {
        let d = GammaDist::new(2.0, 3.0).unwrap();
        // mean = shape * scale
        assert_relative_eq!(d.mean(), 6.0, epsilon = EPS);
        // variance = shape * scale^2
        assert_relative_eq!(d.variance(), 18.0, epsilon = EPS);
        // skewness = 2/sqrt(shape)
        assert_relative_eq!(d.skewness(), consts::SQRT_2, epsilon = EPS);
        // kurtosis_excess = 6/shape
        assert_relative_eq!(d.kurtosis_excess(), 3.0, epsilon = EPS);
        // mode = (shape-1)*scale
        assert_relative_eq!(d.mode(), 3.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 1.0, epsilon = EPS);
    }

    #[test]
    fn test_beta_dist() {
        let d = BetaDist::new(2.0, 5.0).unwrap();
        // mean = alpha / (alpha + beta) = 2/7
        assert_relative_eq!(d.mean(), 2.0 / 7.0, epsilon = EPS);
        // variance = alpha*beta / ((a+b)^2 * (a+b+1))
        assert_relative_eq!(d.variance(), 10.0 / 392.0, epsilon = EPS);
        // mode = (alpha-1)/(alpha+beta-2) = 1/5
        assert_relative_eq!(d.mode(), 0.2, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(1.0), 1.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 1.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(1.0), 0.0, epsilon = EPS);
        // skewness = 2*(b-a)*sqrt(a+b+1) / ((a+b+2)*sqrt(a*b))
        let (a, b): (f64, f64) = (2.0, 5.0);
        let expected_skew = 2.0 * (b - a) * (a + b + 1.0).sqrt() / ((a + b + 2.0) * (a * b).sqrt());
        assert_relative_eq!(d.skewness(), expected_skew, epsilon = EPS);
    }

    #[test]
    fn test_uniform() {
        // standard uniform on [0, 1]
        let d = Uniform::new(0.0, 1.0).unwrap();
        assert_relative_eq!(d.mean(), 0.5, epsilon = EPS);
        assert_relative_eq!(d.median(), 0.5, epsilon = EPS);
        // variance = (b-a)^2 / 12
        assert_relative_eq!(d.variance(), 1.0 / 12.0, epsilon = EPS);
        assert_relative_eq!(d.skewness(), 0.0, epsilon = EPS);
        // kurtosis_excess = -6/5
        assert_relative_eq!(d.kurtosis_excess(), -1.2, epsilon = EPS);
        for x in [0.0, 0.25, 0.5, 0.75, 1.0] {
            // pdf(x) = 1, cdf(x) = x, cdf_c(x) = 1 - x
            assert_relative_eq!(d.pdf(x), 1.0, epsilon = EPS);
            assert_relative_eq!(d.cdf(x), x, epsilon = EPS);
            assert_relative_eq!(d.cdf_c(x), 1.0 - x, epsilon = EPS);
            // quantile(p) = p, quantile_c(q) = 1 - q
            assert_relative_eq!(d.quantile(x), x, epsilon = EPS);
            assert_relative_eq!(d.quantile_c(x), 1.0 - x, epsilon = EPS);
        }

        // uniform on [2, 8]
        let d2 = Uniform::new(2.0, 8.0).unwrap();
        assert_relative_eq!(d2.mean(), 5.0, epsilon = EPS);
        assert_relative_eq!(d2.variance(), 3.0, epsilon = EPS);
        assert_relative_eq!(d2.pdf(5.0), 1.0 / 6.0, epsilon = EPS);
        assert_relative_eq!(d2.quantile(0.25), 3.5, epsilon = EPS);
        assert_relative_eq!(d2.quantile_c(0.25), 6.5, epsilon = EPS);
    }

    #[test]
    fn test_cauchy() {
        let d = Cauchy::new(2.0, 3.0).unwrap();
        // Cauchy has no mean/variance/skewness/kurtosis
        assert!(d.mean().is_nan());
        assert!(d.variance().is_nan());
        assert!(d.skewness().is_nan());
        assert!(d.kurtosis().is_nan());
        assert!(d.kurtosis_excess().is_nan());
        assert_relative_eq!(d.median(), 2.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 2.0, epsilon = EPS);
        // pdf(location) = 1/(pi*scale)
        assert_relative_eq!(d.pdf(2.0), 1.0 / (consts::PI * 3.0), epsilon = EPS);
        assert_relative_eq!(d.cdf(2.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(2.0), 0.5, epsilon = EPS);
        // cdf(x) = 0.5 + arctan((x-loc)/scale)/pi
        assert_relative_eq!(
            d.cdf(5.0),
            0.5 + ((5.0 - 2.0) / 3.0_f64).atan() * consts::FRAC_1_PI,
            epsilon = EPS
        );
        assert_relative_eq!(d.quantile(0.75), 5.0, epsilon = EPS);
        assert_relative_eq!(d.quantile_c(0.25), 5.0, epsilon = EPS);
    }

    #[test]
    fn test_weibull() {
        // shape=1, scale=2 => exponential(1/2)
        let d = Weibull::new(1.0, 2.0).unwrap();
        assert_relative_eq!(d.mean(), 2.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 0.0, epsilon = EPS);
        // cdf(x) = 1 - exp(-(x/scale)^shape)
        assert_relative_eq!(d.cdf(2.0), 1.0 - constants::EXP_MINUS_ONE, epsilon = EPS);
        // cdf_c(x) = exp(-(x/scale)^shape)
        assert_relative_eq!(d.cdf_c(2.0), constants::EXP_MINUS_ONE, epsilon = EPS);
        // pdf(x) = (shape/scale) * (x/scale)^(shape-1) * exp(-(x/scale)^shape)
        assert_relative_eq!(d.pdf(1.0), 0.5 * constants::EXP_MINUS_HALF, epsilon = EPS);
        // median = scale * (ln 2)^(1/shape)
        assert_relative_eq!(d.median(), 2.0 * consts::LN_2, epsilon = EPS);

        // shape=2, scale=1: variance = Gamma(2) - Gamma(1.5)^2 = 1 - pi/4
        let d2 = Weibull::new(2.0, 1.0).unwrap();
        assert_relative_eq!(d2.variance(), 1.0 - consts::FRAC_PI_4, epsilon = EPS);
    }

    #[test]
    fn test_lognormal() {
        let d = Lognormal::new(0.0, 1.0).unwrap();
        // mean = exp(mu + sigma^2/2)
        assert_relative_eq!(d.mean(), (0.5_f64).exp(), epsilon = EPS);
        // variance = (exp(sigma^2) - 1) * exp(2*mu + sigma^2)
        assert_relative_eq!(d.variance(), (consts::E - 1.0) * consts::E, epsilon = EPS);
        // median = exp(mu) = 1
        assert_relative_eq!(d.median(), 1.0, epsilon = EPS);
        // mode = exp(mu - sigma^2) = exp(-1)
        assert_relative_eq!(d.mode(), constants::EXP_MINUS_ONE, epsilon = EPS);
        assert_relative_eq!(d.cdf(1.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(1.0), 0.5, epsilon = EPS);
    }

    #[test]
    fn test_fisher_f() {
        let d = FisherF::new(6.0, 10.0).unwrap();
        // mean = d2/(d2-2)
        assert_relative_eq!(d.mean(), 1.25, epsilon = EPS);
        // variance = 2*d2^2*(d1+d2-2) / (d1*(d2-2)^2*(d2-4))
        assert_relative_eq!(d.variance(), 2800.0 / 2304.0, epsilon = EPS);
        // mode = ((d1-2)/d1) * (d2/(d2+2)) = 5/9
        assert_relative_eq!(d.mode(), 5.0 / 9.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 1.0, epsilon = EPS);
    }

    #[test]
    fn test_rayleigh() {
        let d = Rayleigh::new(2.0).unwrap();
        // mean = sigma * sqrt(pi/2)
        assert_relative_eq!(d.mean(), 2.0 * consts::FRAC_PI_2.sqrt(), epsilon = EPS);
        // variance = (4 - pi)/2 * sigma^2
        assert_relative_eq!(d.variance(), (4.0 - consts::PI) / 2.0 * 4.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 2.0, epsilon = EPS);
        // median = sigma * sqrt(2*ln2)
        assert_relative_eq!(d.median(), 2.0 * (2.0 * consts::LN_2).sqrt(), epsilon = EPS);
        // pdf(x) = (x/sigma^2) * exp(-x^2/(2*sigma^2))
        assert_relative_eq!(d.pdf(2.0), 0.5 * constants::EXP_MINUS_HALF, epsilon = EPS);
        // cdf(x) = 1 - exp(-x^2/(2*sigma^2))
        assert_relative_eq!(d.cdf(2.0), 1.0 - constants::EXP_MINUS_HALF, epsilon = EPS);
        // cdf_c(x) = exp(-x^2/(2*sigma^2))
        assert_relative_eq!(d.cdf_c(2.0), constants::EXP_MINUS_HALF, epsilon = EPS);
    }

    #[test]
    fn test_laplace() {
        let d = Laplace::new(3.0, 2.0).unwrap();
        assert_relative_eq!(d.mean(), 3.0, epsilon = EPS);
        assert_relative_eq!(d.median(), 3.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 3.0, epsilon = EPS);
        // variance = 2*b^2
        assert_relative_eq!(d.variance(), 8.0, epsilon = EPS);
        assert_relative_eq!(d.skewness(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.kurtosis_excess(), 3.0, epsilon = EPS);
        // pdf(location) = 1/(2*b)
        assert_relative_eq!(d.pdf(3.0), 0.25, epsilon = EPS);
        // cdf(x) for x < mu = 0.5*exp((x-mu)/b)
        assert_relative_eq!(d.cdf(1.0), 0.5 * constants::EXP_MINUS_ONE, epsilon = EPS);
        // cdf_c(x) for x < mu = 1 - 0.5*exp((x-mu)/b)
        assert_relative_eq!(
            d.cdf_c(1.0),
            1.0 - 0.5 * constants::EXP_MINUS_ONE,
            epsilon = EPS
        );
    }

    #[test]
    fn test_triangular() {
        let d = Triangular::new(0.0, 3.0, 6.0).unwrap();
        // mean = (a+b+c)/3
        assert_relative_eq!(d.mean(), 3.0, epsilon = EPS);
        // variance = (a^2+b^2+c^2-ab-ac-bc)/18
        assert_relative_eq!(d.variance(), 1.5, epsilon = EPS);
        assert_relative_eq!(d.mode(), 3.0, epsilon = EPS);
        // pdf at mode = 2/(c-a)
        assert_relative_eq!(d.pdf(3.0), 1.0 / 3.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(3.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf(6.0), 1.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 1.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(3.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(6.0), 0.0, epsilon = EPS);
    }

    #[test]
    fn test_extreme_value() {
        let d = ExtremeValue::new(0.0, 1.0).unwrap();
        // mean = location + scale * gamma (Euler-Mascheroni constant)
        assert_relative_eq!(d.mean(), constants::EULER, epsilon = EPS);
        // variance = pi^2/6
        assert_relative_eq!(d.variance(), consts::PI * consts::PI / 6.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 0.0, epsilon = EPS);
        // skewness = 12 * sqrt(6) * zeta(3) / pi^3
        let expected_skew = 12.0 * 6.0_f64.sqrt() * constants::ZETA_THREE / constants::PI_CUBED;
        assert_relative_eq!(d.skewness(), expected_skew, epsilon = EPS);
        // cdf(0) = exp(-1)
        assert_relative_eq!(d.cdf(0.0), constants::EXP_MINUS_ONE, epsilon = EPS);
        // cdf_c(0) = 1 - exp(-1)
        assert_relative_eq!(d.cdf_c(0.0), 1.0 - constants::EXP_MINUS_ONE, epsilon = EPS);
        // pdf(0) = exp(-1)
        assert_relative_eq!(d.pdf(0.0), constants::EXP_MINUS_ONE, epsilon = EPS);
    }

    #[test]
    fn test_logistic() {
        let d = Logistic::new(2.0, 3.0).unwrap();
        assert_relative_eq!(d.mean(), 2.0, epsilon = EPS);
        assert_relative_eq!(d.median(), 2.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 2.0, epsilon = EPS);
        assert_relative_eq!(d.skewness(), 0.0, epsilon = EPS);
        // variance = pi^2 * s^2 / 3
        assert_relative_eq!(
            d.variance(),
            consts::PI * consts::PI * 9.0 / 3.0,
            epsilon = EPS
        );
        assert_relative_eq!(d.kurtosis_excess(), 1.2, epsilon = EPS);
        // pdf(mu) = 1/(4*s)
        assert_relative_eq!(d.pdf(2.0), 1.0 / 12.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(2.0), 0.5, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(2.0), 0.5, epsilon = EPS);
    }

    #[test]
    fn test_pareto() {
        let d = Pareto::new(1.0, 3.0).unwrap();
        // mean = alpha*x_m / (alpha-1)
        assert_relative_eq!(d.mean(), 1.5, epsilon = EPS);
        assert_relative_eq!(d.variance(), 0.75, epsilon = EPS);
        assert_relative_eq!(d.mode(), 1.0, epsilon = EPS);
        // median = x_m * 2^(1/alpha)
        assert_relative_eq!(d.median(), 2.0_f64.powf(1.0 / 3.0), epsilon = EPS);
        // pdf(2) = alpha / x^(alpha+1) = 3/16
        assert_relative_eq!(d.pdf(2.0), 3.0 / 16.0, epsilon = EPS);
        // cdf(2) = 1 - (1/2)^3 = 7/8
        assert_relative_eq!(d.cdf(2.0), 0.875, epsilon = EPS);
        // cdf_c(2) = (1/2)^3 = 1/8
        assert_relative_eq!(d.cdf_c(2.0), 0.125, epsilon = EPS);

        // alpha=5 for skewness check (requires alpha > 3)
        let d2 = Pareto::new(1.0, 5.0).unwrap();
        let expected_skew = 2.0 * 6.0 / (2.0 * (5.0 / 3.0_f64).sqrt());
        assert_relative_eq!(d2.skewness(), expected_skew, epsilon = EPS);
    }

    #[test]
    fn test_inverse_gaussian() {
        let d = InverseGaussian::new(2.0, 3.0).unwrap();
        assert_relative_eq!(d.mean(), 2.0, epsilon = EPS);
        // variance = mu^3 / lambda
        assert_relative_eq!(d.variance(), 8.0 / 3.0, epsilon = EPS);
        // skewness = 3*sqrt(mu/lambda)
        assert_relative_eq!(d.skewness(), 3.0 * (2.0 / 3.0_f64).sqrt(), epsilon = EPS);
        // kurtosis_excess = 15*mu/lambda
        assert_relative_eq!(d.kurtosis_excess(), 10.0, epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_2 = d.cdf(2.0);
        assert_relative_eq!(d.cdf_c(2.0), 1.0 - cdf_2, epsilon = EPS);
    }

    #[test]
    fn test_inverse_chi_squared() {
        let d = InverseChiSquared::new(6.0).unwrap();
        // mean = 1/(df-2)
        assert_relative_eq!(d.mean(), 0.25, epsilon = EPS);
        // variance = 2 / ((df-2)^2 * (df-4))
        assert_relative_eq!(d.variance(), 1.0 / 16.0, epsilon = EPS);
        // mode = 1/(df+2)
        assert_relative_eq!(d.mode(), 0.125, epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_02 = d.cdf(0.2);
        assert_relative_eq!(d.cdf_c(0.2), 1.0 - cdf_02, epsilon = EPS);
    }

    #[test]
    fn test_inverse_gamma() {
        let d = InverseGamma::new(4.0, 2.0).unwrap();
        // mean = beta/(alpha-1)
        assert_relative_eq!(d.mean(), 2.0 / 3.0, epsilon = EPS);
        // variance = beta^2 / ((alpha-1)^2 * (alpha-2))
        assert_relative_eq!(d.variance(), 2.0 / 9.0, epsilon = EPS);
        // mode = beta/(alpha+1)
        assert_relative_eq!(d.mode(), 0.4, epsilon = EPS);
        // skewness = 4*sqrt(alpha-2)/(alpha-3)
        assert_relative_eq!(d.skewness(), 4.0 * consts::SQRT_2, epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_05 = d.cdf(0.5);
        assert_relative_eq!(d.cdf_c(0.5), 1.0 - cdf_05, epsilon = EPS);
    }

    #[test]
    fn test_arcsine() {
        let d = Arcsine::new(0.0, 1.0).unwrap();
        assert_relative_eq!(d.mean(), 0.5, epsilon = EPS);
        assert_relative_eq!(d.median(), 0.5, epsilon = EPS);
        // variance = (b-a)^2 / 8
        assert_relative_eq!(d.variance(), 0.125, epsilon = EPS);
        assert_relative_eq!(d.skewness(), 0.0, epsilon = EPS);
        assert_relative_eq!(d.kurtosis_excess(), -1.5, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf(1.0), 1.0, epsilon = EPS);
        // cdf_c(0.5) = 1 - cdf(0.5) = 0.5 (by symmetry)
        assert_relative_eq!(d.cdf_c(0.5), 0.5, epsilon = EPS);
    }

    #[test]
    fn test_skew_normal() {
        // shape=0 reduces to the normal distribution
        let d = SkewNormal::new(0.0, 1.0, 0.0).unwrap();
        let normal = Normal::new(0.0, 1.0).unwrap();
        assert_same_distribution(&d, &normal, &[-3.0, -1.0, 0.0, 0.5, 2.0]);
        assert_relative_eq!(d.skewness(), 0.0, epsilon = EPS);

        // Positive shape shifts mean right and adds positive skew
        let d2 = SkewNormal::new(0.0, 1.0, 5.0).unwrap();
        assert!(d2.mean() > 0.0);
        assert!(d2.skewness() > 0.0);
    }

    #[test]
    fn test_invalid_parameters() {
        // scale must be positive and finite
        assert!(Cauchy::new(0.0, 0.0).is_none());
        assert!(Cauchy::new(0.0, -1.0).is_none());
        assert!(Cauchy::new(0.0, f64::INFINITY).is_none());
        // location must be finite
        assert!(Normal::new(f64::NAN, 1.0).is_none());
        assert!(Normal::new(f64::INFINITY, 1.0).is_none());
        // lower < upper
        assert!(Uniform::new(1.0, 1.0).is_none());
        assert!(Uniform::new(1.0, 0.0).is_none());
        // lower <= mode <= upper
        assert!(Triangular::new(0.0, 2.0, 1.0).is_none());
        // df > 0
        assert!(StudentsT::new(0.0).is_none());
        assert!(StudentsT::new(f64::INFINITY).is_some());
        assert!(KolmogorovSmirnov::new(0).is_none());
        // lambda >= 0
        assert!(NonCentralChiSquared::new(4.0, -1.0).is_none());

        // the fields aren't validated, and invalid parameters result in NaN
        let d = Cauchy {
            location: 0.0,
            scale: -1.0,
        };
        assert!(d.pdf(0.0).is_nan());
        assert!(d.cdf(0.0).is_nan());
        assert!(d.quantile(0.5).is_nan());
    }

    #[test]
    fn test_kolmogorov_smirnov() {
        let d = KolmogorovSmirnov::new(100).unwrap();
        assert_relative_eq!(d.cdf(0.0), 0.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 1.0, epsilon = EPS);
        // CDF is monotonically increasing
        assert!(d.cdf(0.1) < d.cdf(0.2));
        assert!(d.cdf(0.2) < d.cdf(0.3));
        // cdf_c is monotonically decreasing
        assert!(d.cdf_c(0.1) > d.cdf_c(0.2));
        assert!(d.cdf_c(0.2) > d.cdf_c(0.3));
        // pdf is positive in the interior
        assert!(d.pdf(0.1) > 0.0);
    }

    #[test]
    fn test_non_central_chi_squared() {
        let d = NonCentralChiSquared::new(4.0, 2.0).unwrap();
        // mean = df + lambda
        assert_relative_eq!(d.mean(), 6.0, epsilon = EPS);
        // variance = 2*(df + 2*lambda)
        assert_relative_eq!(d.variance(), 16.0, epsilon = EPS);
        // skewness = 2^(3/2) * (df + 3*lambda) / (df + 2*lambda)^(3/2)
        let expected_skew = 2.0 * consts::SQRT_2 * 10.0 / 8.0_f64.powf(1.5);
        assert_relative_eq!(d.skewness(), expected_skew, epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_5 = d.cdf(5.0);
        assert_relative_eq!(d.cdf_c(5.0), 1.0 - cdf_5, epsilon = EPS);
    }

    #[test]
    fn test_non_central_t() {
        // delta=0 reduces to Student's t
        let d = NonCentralT::new(10.0, 0.0).unwrap();
        let students_t = StudentsT::new(10.0).unwrap();
        assert_same_distribution(&d, &students_t, &[-3.0, -1.0, 0.0, 0.5, 2.0]);
        assert_relative_eq!(d.skewness(), students_t.skewness(), epsilon = EPS);
        assert_relative_eq!(
            d.kurtosis_excess(),
            students_t.kurtosis_excess(),
            epsilon = EPS
        );

        // Positive delta shifts distribution right
        let d2 = NonCentralT::new(10.0, 2.0).unwrap();
        assert!(d2.mean() > 0.0);
    }

    #[test]
    fn test_non_central_beta() {
        // lambda=0 reduces to Beta(2,5)
        let d = NonCentralBeta::new(2.0, 5.0, 0.0).unwrap();
        let beta = BetaDist::new(2.0, 5.0).unwrap();
        assert_same_distribution(&d, &beta, &[0.0, 0.1, 0.3, 0.5, 0.9, 1.0]);
        // Skewness/kurtosis are undefined (returns NaN)
        assert!(d.skewness().is_nan());
        assert!(d.kurtosis_excess().is_nan());

        // Positive lambda increases mean
        let d2 = NonCentralBeta::new(2.0, 5.0, 3.0).unwrap();
        assert!(d2.mean() > 2.0 / 7.0);
    }

    #[test]
    fn test_non_central_f() {
        // lambda=0 reduces to F(6,10)
        let d = NonCentralF::new(6.0, 10.0, 0.0).unwrap();
        assert_relative_eq!(d.mean(), 1.25, epsilon = EPS);

        // mean = d2*(d1+lambda) / (d1*(d2-2))
        let d2 = NonCentralF::new(6.0, 10.0, 2.0).unwrap();
        assert_relative_eq!(d2.mean(), 10.0 * 8.0 / (6.0 * 8.0), epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_1 = d2.cdf(1.0);
        assert_relative_eq!(d2.cdf_c(1.0), 1.0 - cdf_1, epsilon = EPS);
    }
}
