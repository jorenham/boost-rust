/// Common interface for statistical distributions.
///
/// All distributions in the Boost Math library implement this trait, providing
/// access to standard statistical functions.
///
/// Methods with a `_c` suffix compute the complement, e.g. [`cdf_c`](Distribution::cdf_c) is the
/// complement of the [`cdf`](Distribution::cdf). These correspond to calling the Boost function
/// with `complement(dist, x)` as argument.
///
/// # Undefined values
///
/// Values that are mathematically undefined for a distribution, such as the
/// [`mean`](Distribution::mean) of the [`Cauchy`](super::Cauchy) distribution, or the
/// [`variance`](Distribution::variance) of the [`StudentsT`](super::StudentsT) distribution with
/// `df <= 2`, are returned as [`f64::NAN`]. The same holds for arguments outside the domain of a
/// function, e.g. a probability outside `[0, 1]`, and for distributions with invalid parameters.
pub trait Distribution {
    /// Probability density function (PDF) for continuous distributions,
    /// or probability mass function (PMF) for discrete distributions.
    fn pdf(&self, x: f64) -> f64;

    /// Cumulative distribution function.
    fn cdf(&self, x: f64) -> f64;

    /// Survival function (complement of the CDF).
    ///
    /// Computes `1 - cdf(x)` but with greater accuracy than computing
    /// `1.0 - self.cdf(x)` directly, especially when the result is close to zero.
    ///
    /// This calls Boost's `cdf(complement(dist, x))` internally.
    fn cdf_c(&self, x: f64) -> f64;

    /// Quantile function, i.e. the (generalized) inverse of the CDF.
    ///
    /// For continuous distributions this returns the value `x` such that `cdf(x) == p`.
    ///
    /// For discrete distributions the CDF is a step function, so in general there is no `x` such
    /// that `cdf(x) == p`. Boost's default `integer_round_outwards` policy is used in that case,
    /// which rounds the result to an integer outwards: down if `p < 0.5`, and up if `p > 0.5`.
    fn quantile(&self, p: f64) -> f64;

    /// Inverse survival function, i.e. the quantile function of the complement.
    ///
    /// Returns the value `x` such that `cdf_c(x) == q`, i.e. `cdf(x) == 1 - q`.
    /// More accurate than `quantile(1.0 - q)` when `q` is small.
    ///
    /// For discrete distributions the result is rounded outwards, see
    /// [`quantile`](Distribution::quantile).
    ///
    /// This calls Boost's `quantile(complement(dist, q))` internally.
    fn quantile_c(&self, q: f64) -> f64;

    /// Mean (expected value) of the distribution, or `NaN` if undefined.
    fn mean(&self) -> f64;

    /// Variance of the distribution, or `NaN` if undefined.
    fn variance(&self) -> f64;

    /// Standard deviation of the distribution, or `NaN` if undefined.
    fn standard_deviation(&self) -> f64;

    /// Skewness of the distribution, or `NaN` if undefined.
    fn skewness(&self) -> f64;

    /// Kurtosis of the distribution, or `NaN` if undefined.
    fn kurtosis(&self) -> f64;

    /// Excess kurtosis of the distribution (kurtosis - 3), or `NaN` if undefined.
    fn kurtosis_excess(&self) -> f64;

    /// Median of the distribution.
    fn median(&self) -> f64;

    /// Mode of the distribution.
    fn mode(&self) -> f64;
}
