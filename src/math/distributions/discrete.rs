use super::Distribution;
use crate::ffi;

define_distribution! {
    /// Bernoulli distribution with success probability `p`.
    ///
    /// Corresponds to `boost::math::bernoulli_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/bernoulli_dist.html>
    Bernoulli { /// Success probability (0 <= p <= 1).
                p }
    ffi: bernoulli
}

define_distribution! {
    /// Binomial distribution with `n` trials and success probability `p`.
    ///
    /// Corresponds to `boost::math::binomial_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/binomial_dist.html>
    Binomial { /// Number of trials.
               n: u32,
               /// Success probability (0 <= p <= 1).
               p }
    ffi: binomial
}

define_distribution! {
    /// Geometric distribution with success probability `p`.
    ///
    /// Corresponds to `boost::math::geometric_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/geometric_dist.html>
    Geometric { /// Success probability (0 < p <= 1).
                p }
    ffi: geometric
}

define_distribution! {
    /// Hypergeometric distribution with parameters `r`, `n`, and `N`.
    ///
    /// Corresponds to `boost::math::hypergeometric_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/hypergeometric_dist.html>
    #[allow(non_snake_case)]
    #[derive(Eq)]
    Hypergeometric { /// Number of defective items in the population.
                     r: u32,
                     /// Number of items sampled.
                     n: u32,
                     /// Total population size (N).
                     N: u32 }
    ffi: hypergeometric
}

define_distribution! {
    /// Negative binomial distribution with `successes` and success probability `p`.
    ///
    /// Corresponds to `boost::math::negative_binomial_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/negative_binomial_dist.html>
    NegativeBinomial { /// Number of successes.
                       successes: u32,
                       /// Success probability (0 < p <= 1).
                       p }
    ffi: negative_binomial
}

define_distribution! {
    /// Poisson distribution with given `mean`.
    ///
    /// Corresponds to `boost::math::poisson_distribution` in C++.
    /// <https://boost.org/doc/libs/latest/libs/math/doc/html/math_toolkit/dist_ref/dists/poisson_dist.html>
    Poisson { /// Mean (expected value, lambda > 0).
              mean }
    ffi: poisson
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::distributions::Distribution;

    const EPS: f64 = 1e-15;

    #[test]
    fn test_poisson() {
        let d = Poisson::new(4.0).unwrap();
        assert_relative_eq!(d.mean(), 4.0, epsilon = EPS);
        assert_relative_eq!(d.variance(), 4.0, epsilon = EPS);
        // skewness = 1/sqrt(mean)
        assert_relative_eq!(d.skewness(), 0.5, epsilon = EPS);
        // kurtosis_excess = 1/mean
        assert_relative_eq!(d.kurtosis_excess(), 0.25, epsilon = EPS);
        assert_relative_eq!(d.mode(), 4.0, epsilon = EPS);
        // pmf(0) = e^(-4)
        assert_relative_eq!(d.pdf(0.0), (-4.0_f64).exp(), epsilon = EPS);
        // pmf(4) = e^(-4) * 4^4 / 4!
        assert_relative_eq!(d.pdf(4.0), (-4.0_f64).exp() * 256.0 / 24.0, epsilon = EPS);
        // sf + cdf = 1
        let cdf_3 = d.cdf(3.0);
        assert_relative_eq!(d.cdf_c(3.0), 1.0 - cdf_3, epsilon = EPS);
    }

    #[test]
    fn test_binomial() {
        let d = Binomial::new(10, 0.3).unwrap();
        assert_relative_eq!(d.mean(), 3.0, epsilon = EPS);
        assert_relative_eq!(d.variance(), 2.1, epsilon = EPS);
        // skewness = (1 - 2p) / sqrt(n*p*(1-p))
        assert_relative_eq!(d.skewness(), 0.4 / 2.1_f64.sqrt(), epsilon = EPS);
        assert_relative_eq!(d.mode(), 3.0, epsilon = EPS);
        // pmf(0) = (1-p)^n
        assert_relative_eq!(d.pdf(0.0), 0.7_f64.powi(10), epsilon = EPS);
        // pmf(n) = p^n
        assert_relative_eq!(d.pdf(10.0), 0.3_f64.powi(10), epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_3 = d.cdf(3.0);
        assert_relative_eq!(d.cdf_c(3.0), 1.0 - cdf_3, epsilon = EPS);
        // quantiles are rounded outwards, i.e. down if p < 0.5 and up if p > 0.5
        // cdf(1) ≈ 0.149, cdf(2) ≈ 0.383, cdf(4) ≈ 0.850, cdf(5) ≈ 0.953
        assert_eq!(d.quantile(0.3), 1.0);
        assert_eq!(d.quantile(0.9), 5.0);
        assert_eq!(d.quantile_c(0.7), 1.0);
        assert_eq!(d.quantile_c(0.1), 5.0);
    }

    #[test]
    fn test_bernoulli() {
        let d = Bernoulli::new(0.7).unwrap();
        assert_relative_eq!(d.mean(), 0.7, epsilon = EPS);
        // variance = p*(1-p)
        assert_relative_eq!(d.variance(), 0.21, epsilon = EPS);
        // skewness = (1 - 2p) / sqrt(p*(1-p))
        assert_relative_eq!(d.skewness(), -0.4 / 0.21_f64.sqrt(), epsilon = EPS);
        assert_relative_eq!(d.mode(), 1.0, epsilon = EPS);
        assert_relative_eq!(d.pdf(0.0), 0.3, epsilon = EPS);
        assert_relative_eq!(d.pdf(1.0), 0.7, epsilon = EPS);
        assert_relative_eq!(d.cdf(0.0), 0.3, epsilon = EPS);
        assert_relative_eq!(d.cdf(1.0), 1.0, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(0.0), 0.7, epsilon = EPS);
        assert_relative_eq!(d.cdf_c(1.0), 0.0, epsilon = EPS);
    }

    #[test]
    fn test_geometric() {
        let d = Geometric::new(0.25).unwrap();
        // mean = (1-p)/p
        assert_relative_eq!(d.mean(), 3.0, epsilon = EPS);
        // variance = (1-p)/p^2
        assert_relative_eq!(d.variance(), 12.0, epsilon = EPS);
        assert_relative_eq!(d.mode(), 0.0, epsilon = EPS);
        // skewness = (2-p)/sqrt(1-p)
        assert_relative_eq!(d.skewness(), 1.75 / 0.75_f64.sqrt(), epsilon = EPS);
        // pmf(0) = p
        assert_relative_eq!(d.pdf(0.0), 0.25, epsilon = EPS);
        // pmf(1) = p*(1-p)
        assert_relative_eq!(d.pdf(1.0), 0.1875, epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_2 = d.cdf(2.0);
        assert_relative_eq!(d.cdf_c(2.0), 1.0 - cdf_2, epsilon = EPS);
    }

    #[test]
    fn test_negative_binomial() {
        let d = NegativeBinomial::new(5, 0.4).unwrap();
        // mean = r*(1-p)/p
        assert_relative_eq!(d.mean(), 7.5, epsilon = EPS);
        // variance = r*(1-p)/p^2
        assert_relative_eq!(d.variance(), 18.75, epsilon = EPS);
        assert_relative_eq!(d.mode(), 5.0, epsilon = EPS);
        // skewness = (2-p)/sqrt(r*(1-p))
        assert_relative_eq!(d.skewness(), 1.6 / (5.0 * 0.6_f64).sqrt(), epsilon = EPS);
        // cdf_c + cdf = 1
        let cdf_5 = d.cdf(5.0);
        assert_relative_eq!(d.cdf_c(5.0), 1.0 - cdf_5, epsilon = EPS);
    }

    #[test]
    fn test_hypergeometric() {
        // r=30 defective, n=10 sampled, N=100 total
        let d = Hypergeometric::new(30, 10, 100).unwrap();
        // mean = n*r/N
        assert_relative_eq!(d.mean(), 3.0, epsilon = EPS);
        // variance = n*r*(N-r)*(N-n) / (N^2*(N-1))
        let expected_variance = 10.0 * 30.0 * 70.0 * 90.0 / (100.0 * 100.0 * 99.0);
        assert_relative_eq!(d.variance(), expected_variance, epsilon = EPS);
        // CDF monotonicity
        assert!(d.cdf(2.0) < d.cdf(3.0));
        assert!(d.cdf(3.0) < d.cdf(4.0));
        // cdf_c monotonicity (reverse of cdf)
        assert!(d.cdf_c(2.0) > d.cdf_c(3.0));
        assert!(d.cdf_c(3.0) > d.cdf_c(4.0));
    }

    #[test]
    fn test_invalid_parameters() {
        // 0 <= p <= 1
        assert!(Bernoulli::new(1.1).is_none());
        assert!(Binomial::new(10, -0.1).is_none());
        assert!(Binomial::new(10, 1.5).is_none());
        // r <= N and n <= N
        assert!(Hypergeometric::new(30, 10, 20).is_none());
        assert!(Hypergeometric::new(10, 30, 20).is_none());
        // successes > 0
        assert!(NegativeBinomial::new(0, 0.5).is_none());
        // mean > 0
        assert!(Poisson::new(0.0).is_none());
        assert!(Poisson::new(f64::NAN).is_none());
    }
}
