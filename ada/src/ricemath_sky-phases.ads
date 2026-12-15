with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Phases with SPARK_Mode => Off is  --  float math
   package F is new Ricemath_Sky.Frames (Real, Sky);
   package Illumination_Results is new F.Results (Sky.Moon_Illumination);
   package Quarter_Results is new F.Results (Sky.Moon_Quarter);
   --  Apparent ecliptic separation psi; i=atan2(R sin psi,Delta-R cos psi),
   --  fraction=cos(i/2)**2. TT days to radians and disk fraction; km distances.
   --  Invalid jd_tt (nonfinite or outside J2000 +/-365250) is checked first;
   --  position and geometry errors propagate in Rust order.
   function Moon_Illumination (Jd_Tt : Real)
      return Illumination_Results.Result;
   --  Next apparent longitude difference k*pi/2 strictly after TT Jd_Tt.
   --  Scan ten daily samples; bisect to 2**(-30) day or Real resolution.
   --  Returns phase and TT day. Invalid jd_tt includes sampled dates;
   --  position errors propagate; No_Convergence if no quarter is bracketed.
   function Next_Moon_Quarter (Jd_Tt : Real) return Quarter_Results.Result;
end Ricemath_Sky.Phases;
