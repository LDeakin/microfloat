use crate::{
    f4e2m1fn, f6e2m3fn, f6e3m2fn, f8e3m4, f8e4m3, f8e4m3b11fnuz, f8e4m3fn, f8e4m3fnuz, f8e5m2,
    f8e5m2fnuz, f8e8m0fnu,
};

use ::rand_distr::uniform::UniformFloat;
use rand::{Rng, distr::Distribution};

macro_rules! impl_distribution_via_f32 {
    ($type:ty, $distr:ty) => {
        impl Distribution<$type> for $distr {
            fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> $type {
                <$type>::from_f32(<Self as Distribution<f32>>::sample(self, rng))
            }
        }
    };
}

macro_rules! impl_rand_distr {
    ($($type:ty => $sampler:ident),* $(,)?) => {
        $(
            impl_distribution_via_f32!($type, ::rand_distr::StandardNormal);
            impl_distribution_via_f32!($type, ::rand_distr::Exp1);

            impl Distribution<$type> for ::rand_distr::StandardUniform {
                fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> $type {
                    let x: f32 = self.sample(rng);
                    if x == 0.0 {
                        // E8M0 has no zero. Its ZERO constant is the smallest scale.
                        <$type>::ZERO
                    } else {
                        $sampler::round_down(x, <$type>::ONE)
                    }
                }
            }

            impl Distribution<$type> for ::rand_distr::Open01 {
                fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> $type {
                    let x: f32 = self.sample(rng);
                    <$type>::from_f32(x).clamp(<$type>::MIN_POSITIVE_SUBNORMAL, <$type>::ONE.next_down())
                }
            }

            impl Distribution<$type> for ::rand_distr::OpenClosed01 {
                fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> $type {
                    let x: f32 = self.sample(rng);
                    let rounded = <$type>::from_f32(x);
                    if rounded.to_f32() < x {
                        rounded.next_up()
                    } else {
                        rounded
                    }
                }
            }

            impl rand::distr::weighted::Weight for $type {
                const ZERO: Self = Self::ZERO;

                fn checked_add_assign(&mut self, value: &Self) -> Result<(), ()> {
                    *self += *value;
                    Ok(())
                }
            }

            #[derive(Debug, Clone, Copy)]
            pub struct $sampler {
                inner: UniformFloat<f32>,
                exclusive_high: Option<$type>,
            }

            impl $sampler {
                // Map each interval between consecutive values to its lower endpoint.
                // The underlying f32 sampler can itself round up to high.
                fn round_down(x: f32, high: $type) -> $type {
                    let rounded = <$type>::from_f32(x);
                    if rounded.to_f32() > x || rounded >= high {
                        rounded.next_down()
                    } else {
                        rounded
                    }
                }
            }

            impl ::rand_distr::uniform::SampleUniform for $type {
                type Sampler = $sampler;
            }

            impl ::rand_distr::uniform::UniformSampler for $sampler {
                type X = $type;

                fn new<B1, B2>(low: B1, high: B2) -> Result<Self, ::rand_distr::uniform::Error>
                where
                    B1: ::rand_distr::uniform::SampleBorrow<Self::X> + Sized,
                    B2: ::rand_distr::uniform::SampleBorrow<Self::X> + Sized,
                {
                    let high = *high.borrow();
                    Ok(Self {
                        inner: UniformFloat::new(low.borrow().to_f32(), high.to_f32())?,
                        exclusive_high: Some(high),
                    })
                }

                fn new_inclusive<B1, B2>(
                    low: B1,
                    high: B2,
                ) -> Result<Self, ::rand_distr::uniform::Error>
                where
                    B1: ::rand_distr::uniform::SampleBorrow<Self::X> + Sized,
                    B2: ::rand_distr::uniform::SampleBorrow<Self::X> + Sized,
                {
                    Ok(Self {
                        inner: UniformFloat::new_inclusive(low.borrow().to_f32(), high.borrow().to_f32())?,
                        exclusive_high: None,
                    })
                }

                fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Self::X {
                    let x = self.inner.sample(rng);
                    match self.exclusive_high {
                        Some(high) => Self::round_down(x, high),
                        None => <$type>::from_f32(x),
                    }
                }
            }
        )*
    };
}

impl_rand_distr!(
    f8e3m4 => Float8E3M4Sampler,
    f8e4m3 => Float8E4M3Sampler,
    f8e4m3b11fnuz => Float8E4M3B11FnuzSampler,
    f8e4m3fn => Float8E4M3FnSampler,
    f8e4m3fnuz => Float8E4M3FnuzSampler,
    f8e5m2 => Float8E5M2Sampler,
    f8e5m2fnuz => Float8E5M2FnuzSampler,
    f8e8m0fnu => Float8E8M0FnuSampler,
    f4e2m1fn => Float4E2M1FnSampler,
    f6e2m3fn => Float6E2M3FnSampler,
    f6e3m2fn => Float6E3M2FnSampler,
);
