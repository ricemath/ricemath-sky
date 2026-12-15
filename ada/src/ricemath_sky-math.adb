package body Ricemath_Sky.Math
  with SPARK_Mode => Off  --  preserve the order of float operations
is
   Pi_64 : constant Long_Float := 3.141592653589793;
   Tau_64 : constant Long_Float := 2.0 * Pi_64;
   Radians_64 : constant Long_Float := Pi_64 / 180.0;
   Tau : constant Real := Real (Tau_64);

   function Fma_32 (X, Y, Z : Float) return Float
     with Import, Convention => Intrinsic, External_Name => "__builtin_fmaf";
   function Fma_64 (X, Y, Z : Long_Float) return Long_Float
     with Import, Convention => Intrinsic, External_Name => "__builtin_fma";
   function Fma_Extended (X, Y, Z : Long_Long_Float) return Long_Long_Float
     with Import, Convention => Intrinsic, External_Name => "__builtin_fmal";

   function Fma (X, Y, Z : Real) return Real is
   begin
      if Real'Digits <= Float'Digits then
         return Real (Fma_32 (Float (X), Float (Y), Float (Z)));
      elsif Real'Digits <= Long_Float'Digits then
         return Real (Fma_64 (Long_Float (X), Long_Float (Y), Long_Float (Z)));
      else
         return Real (Fma_Extended
           (Long_Long_Float (X), Long_Long_Float (Y), Long_Long_Float (Z)));
      end if;
   end Fma;

   function Atan2 (Y, X : Real) return Real is
   begin
      if X = 0.0 and then Y = 0.0 then
         if Real'Copy_Sign (1.0, X) < 0.0 then
            return Real'Copy_Sign (Real (Pi_64), Y);
         end if;
         return Y;
      end if;
      return Elementary.Arctan (Y, X);
   end Atan2;

   function Modulo (X, Y : Real) return Real is
      R : Real := Real'Remainder (X, Y);
   begin
      if R /= 0.0 and then (R < 0.0) /= (X < 0.0) then
         R := R + Real'Copy_Sign (abs Y, X);
      end if;
      return R;
   end Modulo;

   function Hypot (X, Y : Real) return Real is
      A : constant Real := Real'Max (abs X, abs Y);
      B : constant Real := Real'Min (abs X, abs Y);
   begin
      if A = 0.0 then
         return 0.0;
      end if;
      return A * Sqrt (1.0 + (B / A) * (B / A));
   end Hypot;

   function Deg_To_Rad (X : Real) return Real is
     (Modulo (X, Real (360.0)) * Real (Radians_64));

   function Wrap_Tau (X : Real) return Real is
      R : Real := Modulo (X, Tau);
   begin
      if R < 0.0 then
         R := R + Tau;
      end if;
      if R >= Tau then
         return R - Tau;
      end if;
      return R;
   end Wrap_Tau;
end Ricemath_Sky.Math;
