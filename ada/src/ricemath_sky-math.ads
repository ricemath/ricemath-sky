with Ada.Numerics.Generic_Elementary_Functions;
generic
   type Real is digits <>;
package Ricemath_Sky.Math with SPARK_Mode => Off is  --  float math
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Atan2 (Y, X : Real) return Real;
   function Floor (X : Real) return Real is (Real'Floor (X));
   --  Truncated remainder, with the sign of X. Y must be nonzero.
   function Modulo (X, Y : Real) return Real;
   function Fma (X, Y, Z : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Deg_To_Rad (X : Real) return Real;
   function Wrap_Tau (X : Real) return Real;
   --  A quiet NaN, made by infinity minus infinity at run time.
   function Nan return Real;
end Ricemath_Sky.Math;
