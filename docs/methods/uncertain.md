# Methods: uncertain

The `Measured` type holds a value and a standard deviation. These functions only build it and read it. They use no published method.

## Measured::new

Definition: a measured number is a pair `(value, std_dev)`, both in the unit of the input. A standard deviation is a non-negative finite number, so the code stores the pair when `std_dev` is finite and `std_dev >= 0`. Otherwise it returns `UncertainError::BadStdDev` (an empty `input` name; the `_u` function that calls it adds the name). The value is not checked here: the function that receives the number checks its range, as the plain call does.

## Measured::exact

Definition: an exact number has no uncertainty, so the code stores `(value, 0.0)`. The value is not checked. It cannot fail.

## Measured::value

Definition: the function returns the stored value, with no change. No error.

## Measured::std_dev

Definition: the function returns the stored standard deviation, with no change. It is at least 0 and finite for a number made by `Measured::new` or `Measured::exact`. No error.
