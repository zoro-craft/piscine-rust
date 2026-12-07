use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar:
    Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Copy
    + Sized
{
    type Item;

    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

impl Scalar for u32 {
    type Item = u32;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

impl Scalar for u64 {
    type Item = u64;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

impl Scalar for i32 {
    type Item = i32;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

impl Scalar for i64 {
    type Item = i64;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

impl Scalar for f32 {
    type Item = f32;

    fn zero() -> Self::Item {
        0.0
    }

    fn one() -> Self::Item {
        1.0
    }
}

impl Scalar for f64 {
    type Item = f64;

    fn zero() -> Self::Item {
        0.0
    }

    fn one() -> Self::Item {
        1.0
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Matrix<const W: usize, const H: usize, T>(pub [[T; W]; H]);

impl<const W: usize, const H: usize, T> Matrix<W, H, T>
where
    T: Scalar<Item = T>,
{
    pub fn zero() -> Self {
        Matrix([[T::zero(); W]; H])
    }
}

impl<const S: usize, T> Matrix<S, S, T>
where
    T: Scalar<Item = T>,
{
    pub fn identity() -> Self {
        let mut data = [[T::zero(); S]; S];
        for i in 0..S {
            data[i][i] = T::one();
        }
        Matrix(data)
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W: usize, const H: usize, T>(pub Matrix<W, H, T>);

impl<const W: usize, const H: usize, T> From<[[T; W]; H]> for Wrapper<W, H, T> {
    fn from(matrix: [[T; W]; H]) -> Self {
        Wrapper(Matrix(matrix))
    }
}

impl<const W: usize, const H: usize, T> Add for Wrapper<W, H, T>
where
    T: Scalar<Item = T>,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut data = [[T::zero(); W]; H];
        for i in 0..H {
            for j in 0..W {
                data[i][j] = self.0.0[i][j] + rhs.0.0[i][j];
            }
        }
        Wrapper(Matrix(data))
    }
}

impl<const W: usize, const H: usize, T> Sub for Wrapper<W, H, T>
where
    T: Scalar<Item = T>,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut data = [[T::zero(); W]; H];
        for i in 0..H {
            for j in 0..W {
                data[i][j] = self.0.0[i][j] - rhs.0.0[i][j];
            }
        }
        Wrapper(Matrix(data))
    }
}

impl<const S: usize, T> Mul for Wrapper<S, S, T>
where
    T: Scalar<Item = T>,
{
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut data = [[T::zero(); S]; S];
        for i in 0..S {
            for j in 0..S {
                let mut total = T::zero();
                for k in 0..S {
                    total = total + self.0.0[i][k] * rhs.0.0[k][j];
                }
                data[i][j] = total;
            }
        }
        Wrapper(Matrix(data))
    }
}
