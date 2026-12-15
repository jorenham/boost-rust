//! Statistical distribution bindings for Boost Math.
//!
//! <https://boost.org/doc/libs/latest/libs/math/doc/html/dist.html>
//!
//! Each distribution is represented as a struct that implements the [`Distribution`] trait,
//! providing access to common statistical functions like [`pdf`](Distribution::pdf),
//! [`cdf`](Distribution::cdf), [`quantile`](Distribution::quantile),
//! [`mean`](Distribution::mean), [`variance`](Distribution::variance), etc.
//!
//! # Example
//!
//! ```
//! use boost::math::distributions::{Distribution, Normal};
//!
//! let normal = Normal::new(0.0, 1.0).unwrap(); // mean=0, std_dev=1
//! let density = normal.pdf(1.5);
//! let cumulative = normal.cdf(1.5);
//! let q = normal.quantile(0.95);
//! ```
//!
//! # Parameters
//!
//! The `new` constructor of a distribution returns `None` if the parameters are invalid, e.g.
//! if the scale parameter isn't positive. This is checked by the constructor of the
//! corresponding Boost distribution, so the same rules apply as in Boost.
//!
//! ```
//! use boost::math::distributions::Cauchy;
//!
//! assert!(Cauchy::new(0.0, 1.0).is_some());
//! assert!(Cauchy::new(0.0, 0.0).is_none());
//! assert!(Cauchy::new(f64::NAN, 1.0).is_none());
//! ```
//!
//! The parameters are also public fields, so that they can be read and modified directly, but
//! these aren't validated. All methods of a distribution with invalid parameters return `NaN`.
//!
//! # Distributions
//!
//! ## Continuous Distributions
//!
//! | Distribution             | Parameters                    |
//! | ------------------------ | ----------------------------- |
//! | [`Arcsine`]              | `a`, `b`                      |
//! | [`BetaDist`]             | `alpha`, `beta`               |
//! | [`Cauchy`]               | `location`, `scale`           |
//! | [`ChiSquared`]           | `df`                          |
//! | [`Exponential`]          | `lambda`                      |
//! | [`ExtremeValue`]         | `location`, `scale`           |
//! | [`FisherF`]              | `df1`, `df2`                  |
//! | [`GammaDist`]            | `shape`, `scale`              |
//! | [`InverseChiSquared`]    | `df`                          |
//! | [`InverseGamma`]         | `shape`, `scale`              |
//! | [`InverseGaussian`]      | `mean`, `scale`               |
//! | [`KolmogorovSmirnov`]    | `n`                           |
//! | [`Laplace`]              | `location`, `scale`           |
//! | [`Logistic`]             | `location`, `scale`           |
//! | [`Lognormal`]            | `location`, `scale`           |
//! | [`Normal`]               | `location`, `scale`           |
//! | [`Pareto`]               | `scale`, `shape`              |
//! | [`Rayleigh`]             | `sigma`                       |
//! | [`SkewNormal`]           | `location`, `scale`, `shape`  |
//! | [`StudentsT`]            | `df`                          |
//! | [`Triangular`]           | `lower`, `mode`, `upper`      |
//! | [`Uniform`]              | `lower`, `upper`              |
//! | [`Weibull`]              | `shape`, `scale`              |
//! | [`NonCentralBeta`]       | `alpha`, `beta`, `lambda`     |
//! | [`NonCentralChiSquared`] | `df`, `lambda`                |
//! | [`NonCentralF`]          | `df1`, `df2`, `lambda`        |
//! | [`NonCentralT`]          | `df`, `delta`                 |
//!
//! ## Discrete Distributions
//!
//! | Distribution         | Parameters         |
//! | -------------------- | ------------------ |
//! | [`Bernoulli`]        | `p`                |
//! | [`Binomial`]         | `n`, `p`           |
//! | [`Geometric`]        | `p`                |
//! | [`Hypergeometric`]   | `r`, `n`, `N`      |
//! | [`NegativeBinomial`] | `successes`, `p`   |
//! | [`Poisson`]          | `mean`             |

/// Macro for defining distribution structs and their [`Distribution`] trait
/// implementations.
///
/// Each field defaults to `f64`, but a per-field type may be specified
/// (e.g. `n: u32`) for parameters that are conceptually integer-valued. The fields are passed (in
/// order) to the FFI functions in the `ffi::$ffi` module, which are declared with the
/// `distribution!` macro in `ffi.rs`.
macro_rules! define_distribution {
    (
        $(#[$meta:meta])*
        $Name:ident { $($(#[$field_meta:meta])* $field:ident $(: $ty:ty)?),+ }
        ffi: $ffi:ident
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $Name {
            $(
                $(#[$field_meta])*
                pub $field: define_distribution!(@ty $($ty)?),
            )+
        }

        impl $Name {
            /// Creates a new distribution instance, or returns `None` if the parameters are
            /// invalid.
            ///
            /// The parameters are validated by the constructor of the corresponding Boost
            /// distribution.
            #[allow(non_snake_case)] // e.g. `Hypergeometric::N`
            pub fn new($($field: define_distribution!(@ty $($ty)?)),+) -> Option<Self> {
                let valid = unsafe { ffi::$ffi::valid($($field as _),+) };
                valid.then_some(Self { $($field),+ })
            }
        }

        impl Distribution for $Name {
            fn pdf(&self, x: f64) -> f64 {
                unsafe { ffi::$ffi::pdf($(self.$field as _,)+ x) }
            }
            fn cdf(&self, x: f64) -> f64 {
                unsafe { ffi::$ffi::cdf($(self.$field as _,)+ x) }
            }
            fn cdf_c(&self, x: f64) -> f64 {
                unsafe { ffi::$ffi::cdf_c($(self.$field as _,)+ x) }
            }
            fn quantile(&self, p: f64) -> f64 {
                unsafe { ffi::$ffi::quantile($(self.$field as _,)+ p) }
            }
            fn quantile_c(&self, q: f64) -> f64 {
                unsafe { ffi::$ffi::quantile_c($(self.$field as _,)+ q) }
            }
            fn mean(&self) -> f64 {
                unsafe { ffi::$ffi::mean($(self.$field as _),+) }
            }
            fn variance(&self) -> f64 {
                unsafe { ffi::$ffi::variance($(self.$field as _),+) }
            }
            fn standard_deviation(&self) -> f64 {
                unsafe { ffi::$ffi::std_dev($(self.$field as _),+) }
            }
            fn skewness(&self) -> f64 {
                unsafe { ffi::$ffi::skewness($(self.$field as _),+) }
            }
            fn kurtosis(&self) -> f64 {
                unsafe { ffi::$ffi::kurtosis($(self.$field as _),+) }
            }
            fn kurtosis_excess(&self) -> f64 {
                unsafe { ffi::$ffi::kurtosis_excess($(self.$field as _),+) }
            }
            fn median(&self) -> f64 {
                unsafe { ffi::$ffi::median($(self.$field as _),+) }
            }
            fn mode(&self) -> f64 {
                unsafe { ffi::$ffi::mode($(self.$field as _),+) }
            }
        }
    };
    (@ty) => { f64 };
    (@ty $ty:ty) => { $ty };
}

mod continuous;
mod discrete;
mod traits;

pub use continuous::*;
pub use discrete::*;
pub use traits::Distribution;
