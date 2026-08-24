use std::fmt;
use std::ops::{Add, Div, Mul, Rem, Sub};

use crate::t_enum::Degree;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tri<T> {
    value: T,
    degree: Degree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriError {
    LimitMustResolveToTrueOrFalse,
    RequiresTrue(Degree),
}

pub type ResolveError = TriError;

impl fmt::Display for TriError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TriError::LimitMustResolveToTrueOrFalse => {
                write!(f, "Limit can only collapse into T or F")
            }
            TriError::RequiresTrue(degree) => write!(f, "Expected T, found {}", degree),
        }
    }
}

impl<T> Tri<T> {
    pub fn new(value: T) -> Self {
        Self::with_degree(value, Degree::L)
    }

    pub fn with_degree(value: T, degree: Degree) -> Self {
        Self { value, degree }
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn value_mut(&mut self) -> &mut T {
        &mut self.value
    }

    pub fn into_value(self) -> T {
        self.value
    }

    pub fn degree(&self) -> Degree {
        self.degree
    }

    pub fn change_value(&mut self, value: T) -> &mut Self {
        self.value = value;
        self
    }

    pub fn replace(&mut self, value: T, degree: Degree) -> &mut Self {
        self.value = value;
        self.degree = degree;
        self
    }

    pub fn changed_value(mut self, value: T) -> Self {
        self.value = value;
        self
    }

    pub fn changed_degree(mut self, degree: Degree) -> Self {
        self.degree = degree;
        self
    }

    pub fn replaced(mut self, value: T, degree: Degree) -> Self {
        self.value = value;
        self.degree = degree;
        self
    }

    pub fn change_degree(&mut self, degree: Degree) -> &mut Self {
        self.degree = degree;
        self
    }

    pub fn is_true(&self) -> bool {
        self.degree.is_true()
    }

    pub fn is_false(&self) -> bool {
        self.degree.is_false()
    }

    pub fn is_limit(&self) -> bool {
        self.degree.is_limit()
    }

    pub fn truth_value(&self) -> Option<bool> {
        match self.degree {
            Degree::T => Some(true),
            Degree::F => Some(false),
            Degree::L => None,
        }
    }

    pub fn require_true(&self) -> Result<&T, TriError> {
        if self.is_true() {
            Ok(&self.value)
        } else {
            Err(TriError::RequiresTrue(self.degree))
        }
    }

    pub fn when_true<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        if self.is_true() {
            Some(f(&self.value))
        } else {
            None
        }
    }

    pub fn when_false<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        if self.is_false() {
            Some(f(&self.value))
        } else {
            None
        }
    }

    pub fn when_limit<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        if self.is_limit() {
            Some(f(&self.value))
        } else {
            None
        }
    }

    pub fn collapse_to(&mut self, degree: Degree) -> Result<(), ResolveError> {
        match degree {
            Degree::T | Degree::F => {
                self.degree = degree;
                Ok(())
            }
            Degree::L => Err(TriError::LimitMustResolveToTrueOrFalse),
        }
    }

    pub fn try_collapse_limit_to(&mut self, degree: Degree) -> Result<(), ResolveError> {
        if self.is_limit() {
            self.collapse_to(degree)
        } else {
            Ok(())
        }
    }

    pub fn resolve_with(&mut self, rule: impl FnOnce(&T) -> bool) -> &mut Self {
        if self.is_limit() {
            self.degree = if rule(&self.value) {
                Degree::T
            } else {
                Degree::F
            };
        }
        self
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Tri<U> {
        Tri::with_degree(f(self.value), self.degree)
    }

    pub fn tand_1<U>(&self, other: &Tri<U>) -> Degree {
        self.degree.tand_1(other.degree)
    }

    pub fn tand_2<U>(&self, other: &Tri<U>) -> Degree {
        self.degree.tand_2(other.degree)
    }

    pub fn tand_3<U>(&self, other: &Tri<U>) -> Degree {
        self.degree.tand_3(other.degree)
    }

    pub fn tor_1<U>(&self, other: &Tri<U>) -> Degree {
        self.degree.tor_1(other.degree)
    }

    pub fn tor_2<U>(&self, other: &Tri<U>) -> Degree {
        self.degree.tor_2(other.degree)
    }

    pub fn tor_3<U>(&self, other: &Tri<U>) -> Degree {
        self.degree.tor_3(other.degree)
    }

    pub fn tnot_1(&self) -> Degree {
        self.degree.tnot_1()
    }

    pub fn tnot_2(&self) -> Degree {
        self.degree.tnot_2()
    }

    pub fn tnot_3(&self) -> Degree {
        self.degree.tnot_3()
    }

    pub fn tnot_4(&self) -> Degree {
        self.degree.tnot_4()
    }

    fn combine(self, rhs: Self, degree: Degree, f: impl FnOnce(T, T) -> T) -> Self {
        Tri::with_degree(f(self.value, rhs.value), degree)
    }
}

impl<T: Default> Default for Tri<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: fmt::Display> fmt::Display for Tri<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.value, self.degree)
    }
}

impl<T: Add<Output = T>> Tri<T> {
    pub fn tplus_1(self, rhs: Self) -> Self {
        let degree = self.degree.tand_1(rhs.degree);
        self.combine(rhs, degree, |left, right| left + right)
    }

    pub fn tplus_2(self, rhs: Self) -> Self {
        let degree = self.degree.tand_2(rhs.degree);
        self.combine(rhs, degree, |left, right| left + right)
    }

    pub fn tplus_3(self, rhs: Self) -> Self {
        let degree = self.degree.tand_3(rhs.degree);
        self.combine(rhs, degree, |left, right| left + right)
    }
}

impl<T: Sub<Output = T>> Tri<T> {
    pub fn tsub_1(self, rhs: Self) -> Self {
        let degree = self.degree.tand_1(rhs.degree);
        self.combine(rhs, degree, |left, right| left - right)
    }

    pub fn tsub_2(self, rhs: Self) -> Self {
        let degree = self.degree.tand_2(rhs.degree);
        self.combine(rhs, degree, |left, right| left - right)
    }

    pub fn tsub_3(self, rhs: Self) -> Self {
        let degree = self.degree.tand_3(rhs.degree);
        self.combine(rhs, degree, |left, right| left - right)
    }
}

impl<T: Mul<Output = T>> Tri<T> {
    pub fn tmul_1(self, rhs: Self) -> Self {
        let degree = self.degree.tand_1(rhs.degree);
        self.combine(rhs, degree, |left, right| left * right)
    }

    pub fn tmul_2(self, rhs: Self) -> Self {
        let degree = self.degree.tand_2(rhs.degree);
        self.combine(rhs, degree, |left, right| left * right)
    }

    pub fn tmul_3(self, rhs: Self) -> Self {
        let degree = self.degree.tand_3(rhs.degree);
        self.combine(rhs, degree, |left, right| left * right)
    }
}

impl<T: Div<Output = T>> Tri<T> {
    pub fn tdiv_1(self, rhs: Self) -> Self {
        let degree = self.degree.tand_1(rhs.degree);
        self.combine(rhs, degree, |left, right| left / right)
    }

    pub fn tdiv_2(self, rhs: Self) -> Self {
        let degree = self.degree.tand_2(rhs.degree);
        self.combine(rhs, degree, |left, right| left / right)
    }

    pub fn tdiv_3(self, rhs: Self) -> Self {
        let degree = self.degree.tand_3(rhs.degree);
        self.combine(rhs, degree, |left, right| left / right)
    }
}

impl<T: Rem<Output = T>> Tri<T> {
    pub fn tmod_1(self, rhs: Self) -> Self {
        let degree = self.degree.tand_1(rhs.degree);
        self.combine(rhs, degree, |left, right| left % right)
    }

    pub fn tmod_2(self, rhs: Self) -> Self {
        let degree = self.degree.tand_2(rhs.degree);
        self.combine(rhs, degree, |left, right| left % right)
    }

    pub fn tmod_3(self, rhs: Self) -> Self {
        let degree = self.degree.tand_3(rhs.degree);
        self.combine(rhs, degree, |left, right| left % right)
    }
}

impl<T: Add<Output = T>> Add for Tri<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self.tplus_1(rhs)
    }
}

impl<T: Sub<Output = T>> Sub for Tri<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.tsub_1(rhs)
    }
}

impl<T: Mul<Output = T>> Mul for Tri<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        self.tmul_1(rhs)
    }
}

impl<T: Div<Output = T>> Div for Tri<T> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        self.tdiv_1(rhs)
    }
}

impl<T: Rem<Output = T>> Rem for Tri<T> {
    type Output = Self;

    fn rem(self, rhs: Self) -> Self::Output {
        self.tmod_1(rhs)
    }
}

impl<T: PartialOrd> Tri<T> {
    fn compare_with(&self, value: bool, degree: Degree) -> Tri<bool> {
        Tri::with_degree(value, degree)
    }

    pub fn tlt_1(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value < rhs.value, self.degree.tand_1(rhs.degree))
    }

    pub fn tlt_2(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value < rhs.value, self.degree.tand_2(rhs.degree))
    }

    pub fn tlt_3(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value < rhs.value, self.degree.tand_3(rhs.degree))
    }

    pub fn tleq_1(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value <= rhs.value, self.degree.tand_1(rhs.degree))
    }

    pub fn tleq_2(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value <= rhs.value, self.degree.tand_2(rhs.degree))
    }

    pub fn tleq_3(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value <= rhs.value, self.degree.tand_3(rhs.degree))
    }

    pub fn tgt_1(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value > rhs.value, self.degree.tand_1(rhs.degree))
    }

    pub fn tgt_2(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value > rhs.value, self.degree.tand_2(rhs.degree))
    }

    pub fn tgt_3(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value > rhs.value, self.degree.tand_3(rhs.degree))
    }

    pub fn tgeq_1(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value >= rhs.value, self.degree.tand_1(rhs.degree))
    }

    pub fn tgeq_2(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value >= rhs.value, self.degree.tand_2(rhs.degree))
    }

    pub fn tgeq_3(&self, rhs: &Self) -> Tri<bool> {
        self.compare_with(self.value >= rhs.value, self.degree.tand_3(rhs.degree))
    }
}

impl<T: PartialEq> Tri<T> {
    pub fn teq_1(&self, rhs: &Self) -> Tri<bool> {
        Tri::with_degree(self.value == rhs.value, self.degree.tand_1(rhs.degree))
    }

    pub fn teq_2(&self, rhs: &Self) -> Tri<bool> {
        Tri::with_degree(self.value == rhs.value, self.degree.tand_2(rhs.degree))
    }

    pub fn teq_3(&self, rhs: &Self) -> Tri<bool> {
        Tri::with_degree(self.value == rhs.value, self.degree.tand_3(rhs.degree))
    }

    pub fn tneq_1(&self, rhs: &Self) -> Tri<bool> {
        Tri::with_degree(self.value != rhs.value, self.degree.tand_1(rhs.degree))
    }

    pub fn tneq_2(&self, rhs: &Self) -> Tri<bool> {
        Tri::with_degree(self.value != rhs.value, self.degree.tand_2(rhs.degree))
    }

    pub fn tneq_3(&self, rhs: &Self) -> Tri<bool> {
        Tri::with_degree(self.value != rhs.value, self.degree.tand_3(rhs.degree))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::t_enum::Degree::{F, L, T};
    use crate::tri;

    #[test]
    fn tri_defaults_to_limit() {
        let value = Tri::new(10);
        assert_eq!(*value.value(), 10);
        assert_eq!(value.degree(), L);
    }

    #[test]
    fn macro_builds_expected_degrees() {
        assert_eq!(tri!(10).degree(), L);
        assert_eq!(tri!(10, T).degree(), T);
        assert_eq!(tri!(10, F).degree(), F);
        assert_eq!(tri!(10, L).degree(), L);
    }

    #[test]
    fn strong_negation_preserves_limit() {
        assert_eq!(T.tnot_1(), F);
        assert_eq!(L.tnot_1(), L);
        assert_eq!(F.tnot_1(), T);
    }

    #[test]
    fn peircean_and_or_preferences_match_table_two() {
        assert_eq!(T.tand_1(L), L);
        assert_eq!(T.tand_2(L), L);
        assert_eq!(T.tand_3(L), T);

        assert_eq!(F.tor_1(L), L);
        assert_eq!(T.tor_2(L), L);
        assert_eq!(F.tor_3(L), F);
    }

    #[test]
    fn arithmetic_keeps_value_and_propagates_degree() {
        let result = tri!(10, T) + tri!(5, L);
        assert_eq!(*result.value(), 15);
        assert_eq!(result.degree(), L);

        let result = tri!(10, T).tplus_3(tri!(5, L));
        assert_eq!(*result.value(), 15);
        assert_eq!(result.degree(), T);
    }

    #[test]
    fn relational_returns_triadic_bool() {
        let result = tri!(10, T).tlt_1(&tri!(20, L));
        assert_eq!(*result.value(), true);
        assert_eq!(result.degree(), L);
    }

    #[test]
    fn limit_cannot_collapse_to_limit() {
        let mut value = tri!(10);
        assert_eq!(
            value.collapse_to(L),
            Err(ResolveError::LimitMustResolveToTrueOrFalse)
        );
        value.collapse_to(T).unwrap();
        assert_eq!(value.degree(), T);
    }

    #[test]
    fn degree_can_be_updated_explicitly() {
        let mut value = tri!(10);
        value.change_value(20);
        assert_eq!(*value.value(), 20);
        value.replace(30, F);
        assert_eq!(*value.value(), 30);
        assert_eq!(value.degree(), F);
        value.change_degree(T);
        assert_eq!(value.degree(), T);
        value.change_degree(F);
        assert_eq!(value.degree(), F);
        value.change_degree(L);
        assert_eq!(value.degree(), L);
    }

    #[test]
    fn immutable_update_helpers_return_new_values() {
        let value = tri!(10).changed_value(20).changed_degree(T).replaced(30, F);
        assert_eq!(*value.value(), 30);
        assert_eq!(value.degree(), F);
    }

    #[test]
    fn limit_collapse_only_changes_limit_values() {
        let mut value = tri!(10);
        value.try_collapse_limit_to(F).unwrap();
        assert_eq!(value.degree(), F);

        value.try_collapse_limit_to(T).unwrap();
        assert_eq!(value.degree(), F);
    }

    #[test]
    fn truth_and_execution_helpers_use_degree() {
        let true_value = tri!("run", T);
        let false_value = tri!("skip", F);
        let limit_value = tri!("wait", L);

        assert_eq!(true_value.truth_value(), Some(true));
        assert_eq!(false_value.truth_value(), Some(false));
        assert_eq!(limit_value.truth_value(), None);
        assert!(true_value.is_true());
        assert_eq!(true_value.require_true(), Ok(&"run"));
        assert_eq!(false_value.require_true(), Err(TriError::RequiresTrue(F)));
        assert_eq!(limit_value.when_limit(|v| v.len()), Some(4));
        assert_eq!(false_value.when_false(|v| v.len()), Some(4));
        assert_eq!(true_value.when_true(|v| v.len()), Some(3));
    }

    #[test]
    fn resolve_with_collapses_limit_from_rule() {
        let mut value = tri!(12);
        value.resolve_with(|v| *v > 10);
        assert_eq!(value.degree(), T);

        value.change_degree(L).resolve_with(|v| *v < 10);
        assert_eq!(value.degree(), F);

        value.resolve_with(|_| true);
        assert_eq!(value.degree(), F);
    }

    #[test]
    fn all_relational_variants_return_expected_degrees() {
        let left = tri!(10, T);
        let right = tri!(20, L);

        assert_eq!(left.tlt_1(&right).degree(), L);
        assert_eq!(left.tlt_2(&right).degree(), L);
        assert_eq!(left.tlt_3(&right).degree(), T);

        assert_eq!(left.tleq_2(&right).degree(), L);
        assert_eq!(right.tgt_3(&left).degree(), T);
        assert_eq!(right.tgeq_3(&left).degree(), T);
        assert_eq!(left.teq_2(&right).degree(), L);
        assert_eq!(left.teq_3(&right).degree(), T);
        assert_eq!(left.tneq_2(&right).degree(), L);
        assert_eq!(left.tneq_3(&right).degree(), T);
    }
}
