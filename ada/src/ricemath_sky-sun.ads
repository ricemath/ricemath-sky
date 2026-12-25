with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Sun with SPARK_Mode => Off is  --  float math
   package F is new Ricemath_Sky.Frames (Real, Sky);
   package Position_Results is new F.Results (Sky.Sun_Position);
   --  Equation of centre through sin(3M). TT days to radians and au.
   --  Error: jd_tt not finite or outside J2000 +/-365250 days.
   function Sun_Position (Jd_Tt : Real) return Position_Results.Result;
   --  L0 - 0.0057183 degrees - RA + dpsi*cos(eps), radians (-pi, pi].
   --  TT days; errors as Sun_Position.
   function Equation_Of_Time (Jd_Tt : Real) return F.Real_Results.Result;
   --  GAST + longitude - RA, radians [0, 2 pi). UT1 days, delta_t seconds.
   --  Errors in order: jd_ut1, delta_t, finite longitude, converted jd_tt.
   function Sun_Hour_Angle (Jd_Ut1, Delta_T, Longitude : Real)
      return F.Real_Results.Result;
   --  Rotate the geocentric Sun to azimuth and altitude, radians.
   --  UT1 days, delta_t seconds, latitude/longitude radians; no refraction.
   --  Errors: jd_ut1, delta_t, latitude, longitude, then converted jd_tt.
   function Sun_Horizontal (Jd_Ut1, Delta_T, Latitude, Longitude : Real)
      return F.Horizontal_Results.Result;

   --  Numbers with an uncertainty for Sun_Position: a Measured jd_tt and an
   --  optional correlation matrix (a 1 x 1 matrix). Each of the five
   --  outputs has its own std_dev and gradient; the value has the bits of
   --  the plain call. No seam: the wrap of an angle to [0, 2 pi) changes a
   --  value by a whole turn and no derivative. A jd_tt within 2 std_dev of
   --  the range edge gives near_limit: jd_tt. A bad std_dev or a core error
   --  raises Binding_Error.
   subtype Measured is F.Measured;
   subtype Propagated is F.Propagated;
   subtype Matrix is F.Matrix;

   type Position_Propagated is record
      True_Longitude     : Propagated (1);
      Apparent_Longitude : Propagated (1);
      Distance           : Propagated (1);
      Right_Ascension    : Propagated (1);
      Declination        : Propagated (1);
   end record;

   function Sun_Position
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Position_Propagated;

   --  Numbers with an uncertainty for the three other functions of the Sun
   --  (a Measured for each real input, in the order of the plain call, and
   --  an optional correlation matrix). The value has the bits of the plain
   --  call. The gradient is a central difference (one Richardson step) of
   --  the plain call, not a closed formula; the wrap of an angle changes a
   --  value by a whole turn and is removed from the difference. Sun_Horizontal
   --  raises Binding_Error "unavailable: ..." at the zenith when an input
   --  has std_dev > 0 (the azimuth has no slope there).
   function Equation_Of_Time
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr) return Propagated;

   function Sun_Hour_Angle
     (Jd_Ut1, Delta_T, Longitude : Measured; Corr : Matrix := F.U.No_Corr)
      return Propagated;

   --  A is the azimuth and B the altitude.
   function Sun_Horizontal
     (Jd_Ut1, Delta_T, Latitude, Longitude : Measured;
      Corr : Matrix := F.U.No_Corr) return F.Pair;
end Ricemath_Sky.Sun;
