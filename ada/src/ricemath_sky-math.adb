package body Ricemath_Sky.Math with SPARK_Mode => Off is  --  float order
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
     (if Real'Digits <= Float'Digits then
        Real (Fma_32 (Float (X), Float (Y), Float (Z)))
      elsif Real'Digits <= Long_Float'Digits then
        Real (Fma_64 (Long_Float (X), Long_Float (Y), Long_Float (Z)))
      else Real (Fma_Extended
        (Long_Long_Float (X), Long_Long_Float (Y), Long_Long_Float (Z))));
   function Atan2 (Y, X : Real) return Real is
     (if X /= 0.0 or Y /= 0.0 then Elementary.Arctan (Y, X)
      elsif Real'Copy_Sign (1.0, X) < 0.0 then
        Real'Copy_Sign (Real (Pi_64), Y)
      else Y);
   function Modulo (X, Y : Real) return Real is
      R : constant Real := Real'Remainder (X, Y);
   begin
      return (if R /= 0.0 and then (R < 0.0) /= (X < 0.0)
              then R + Real'Copy_Sign (abs Y, X) else R);
   end Modulo;
   function Hypot (X, Y : Real) return Real is
      A : constant Real := Real'Max (abs X, abs Y);
      B : constant Real := Real'Min (abs X, abs Y);
   begin
      return (if A = 0.0 then 0.0
              else A * Elementary.Sqrt (1.0 + (B / A) * (B / A)));
   end Hypot;
   function Deg_To_Rad (X : Real) return Real is
     (Modulo (X, Real (360.0)) * Real (Radians_64));
   function Wrap_Tau (X : Real) return Real is
      R : constant Real := Modulo (X, Tau);
      Positive_R : constant Real := (if R < 0.0 then R + Tau else R);
   begin
      return (if Positive_R >= Tau then Positive_R - Tau else Positive_R);
   end Wrap_Tau;
   function Nan return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      return Big - Big;
   end Nan;

end Ricemath_Sky.Math;
