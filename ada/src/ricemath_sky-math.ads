with Ada.Numerics.Generic_Elementary_Functions;

--  Float operations used by the core. Math functions use the Ada runtime.
generic
   type Real is digits <>;
package Ricemath_Sky.Math
  with SPARK_Mode => Off  --  elementary functions use float arithmetic
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Sin (X : Real) return Real renames Elementary.Sin;
   function Cos (X : Real) return Real renames Elementary.Cos;
   function Tan (X : Real) return Real renames Elementary.Tan;
   function Asin (X : Real) return Real renames Elementary.Arcsin;
   function Atan2 (Y, X : Real) return Real;
   function Sqrt (X : Real) return Real renames Elementary.Sqrt;
   function Floor (X : Real) return Real is (Real'Floor (X));
   --  Truncated remainder, with the sign of X. Y must be nonzero.
   function Modulo (X, Y : Real) return Real;
   --  The compiler intrinsic preserves the single rounding of Rust fma.
   --  It is an arithmetic primitive, with no ported libm code.
   function Fma (X, Y, Z : Real) return Real
     with Import, Convention => Intrinsic, External_Name => "__builtin_fma";
   function Hypot (X, Y : Real) return Real;
   function Deg_To_Rad (X : Real) return Real;
   function Wrap_Tau (X : Real) return Real;
end Ricemath_Sky.Math;
