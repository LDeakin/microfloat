#![cfg(feature = "rand_distr")]

use microfloat::*;
use rand::{Rng, RngCore};
use rand_distr::Distribution;

#[test]
fn rand_distr_samples() {
    let mut rng = rand::rng();
    let _: f8e4m3 = rng.sample(rand_distr::StandardUniform);
    let _: f8e4m3 = rng.sample(rand_distr::StandardNormal);
    let _: f8e4m3 = rng.sample(rand_distr::Exp1);
    let _: f8e4m3 = rng.sample(rand_distr::Open01);
    let _: f8e4m3 = rng.sample(rand_distr::OpenClosed01);

    let mut weight = <f8e4m3 as rand::distr::weighted::Weight>::ZERO;
    <f8e4m3 as rand::distr::weighted::Weight>::checked_add_assign(&mut weight, &f8e4m3::ONE)
        .unwrap();
    assert_eq!(weight, f8e4m3::ONE);

    let uniform = rand_distr::Uniform::new(f8e4m3::ZERO, f8e4m3::ONE).unwrap();
    let _: f8e4m3 = rng.sample(uniform);
    let inclusive = rand_distr::Uniform::new_inclusive(f8e4m3::ZERO, f8e4m3::ONE).unwrap();
    let sample: f8e4m3 = inclusive.sample(&mut rng);
    assert!(sample >= f8e4m3::ZERO && sample <= f8e4m3::ONE);

    assert!(rand_distr::Uniform::new(f8e4m3::ONE, f8e4m3::ZERO).is_err());
    assert!(rand_distr::Uniform::new_inclusive(f8e4m3::ONE, f8e4m3::ZERO).is_err());
}

// Exercise both ends of the underlying f32 distributions deterministically.
struct FixedByte(u8);

impl RngCore for FixedByte {
    fn next_u32(&mut self) -> u32 {
        u32::from_ne_bytes([self.0; 4])
    }

    fn next_u64(&mut self) -> u64 {
        u64::from_ne_bytes([self.0; 8])
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        dest.fill(self.0);
    }
}

#[test]
fn uniform_bounds() {
    macro_rules! check {
        ($($ty:ty),* $(,)?) => {$(
            let one = <$ty>::ONE;
            let adjacent = rand_distr::Uniform::new(one, one.next_up()).unwrap();
            let inclusive = rand_distr::Uniform::new_inclusive(one, one.next_up()).unwrap();
            for byte in 0..=u8::MAX {
                let mut rng = FixedByte(byte);
                let unit: $ty = rng.sample(rand_distr::StandardUniform);
                let open: $ty = rng.sample(rand_distr::Open01);
                let open_closed: $ty = rng.sample(rand_distr::OpenClosed01);
                assert!((0.0..1.0).contains(&unit.to_f32()));
                assert!(open.to_f32() > 0.0 && open < one);
                assert!(open_closed.to_f32() > 0.0 && open_closed <= one);
                assert_eq!(adjacent.sample(&mut rng), one);
            }
            assert_eq!(inclusive.sample(&mut FixedByte(0)), one);
            assert_eq!(inclusive.sample(&mut FixedByte(255)), one.next_up());
        )*};
    }
    check!(
        f8e3m4,
        f8e4m3,
        f8e4m3b11fnuz,
        f8e4m3fn,
        f8e4m3fnuz,
        f8e5m2,
        f8e5m2fnuz,
        f8e8m0fnu,
        f4e2m1fn,
        f6e2m3fn,
        f6e3m2fn,
    );
}

#[test]
fn four_bit_uniform_uses_both_halves() {
    let half = f4e2m1fn::from_f32(0.5);
    let dist = rand_distr::Uniform::new(f4e2m1fn::ZERO, f4e2m1fn::ONE).unwrap();
    for byte in 0..=u8::MAX {
        let expected = if byte < 128 { f4e2m1fn::ZERO } else { half };
        assert_eq!(dist.sample(&mut FixedByte(byte)), expected);
        assert_eq!(FixedByte(byte).random::<f4e2m1fn>(), expected);
    }
}
