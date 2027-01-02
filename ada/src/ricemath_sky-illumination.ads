--  Illumination: the phase angle, the illuminated fraction and the position
--  angle of the bright limb of the Moon. Angles are in radians. Same checks
--  and same order as src/illumination.rs.
with Ricemath_Sky.Types;
with Ricemath_Sky.Uncertain;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Illumination
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  A value or an error.
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Phase angle at the Moon, radians in [0, pi]:
   --  i = atan2 (R sin psi, Delta - R cos psi). Inputs: elongation psi in
   --  radians, sun_distance_km R and moon_distance_km Delta in km. Errors in
   --  this order: elongation (finite, in [0, pi]), sun_distance_km,
   --  moon_distance_km (finite, above 0).
   function Phase_Angle
     (Elongation, Sun_Distance_Km, Moon_Distance_Km : Real) return Result;

   --  Illuminated fraction k = cos (i / 2) ** 2, from 0 to 1. Input: phase
   --  angle i in radians. Error: phase_angle (not finite or not in [0, pi]).
   function Illuminated_Fraction (Phase_Angle : Real) return Result;

   --  Batch form of Illuminated_Fraction. Output has the length of the input
   --  table. An element with an invalid input is NaN in Output; the others
   --  are still computed. Bad_Index is the position (from 0) of the first
   --  invalid element, or -1; Fault is its error, or Ok.
   procedure Illuminated_Fraction_Batch
     (Phase_Angle : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   with Pre => Output'Length = Phase_Angle'Length;

   --  Position angle of the bright limb, radians in [0, 2 pi), north towards
   --  east: chi = atan2 (cos d0 sin (a0 - a),
   --  sin d0 cos d - cos d0 sin d cos (a0 - a)). Inputs in radians. Errors in
   --  argument order: sun_right_ascension, sun_declination,
   --  moon_right_ascension, moon_declination.
   function Bright_Limb_Angle
     (Sun_Right_Ascension, Sun_Declination,
      Moon_Right_Ascension, Moon_Declination : Real) return Result;

   --  Numbers with an uncertainty: same names, a Measured (value, std_dev)
   --  for each input in the order of the plain call, and an optional
   --  correlation matrix (the identity when it is left out). The value has
   --  the bits of the plain call; the std_dev uses the full gradient and
   --  the correlation matrix. There is no seam. Bright_Limb_Angle has no
   --  single slope when the Sun and the Moon are in the same or the opposite
   --  direction: the call raises Binding_Error ("unavailable") when an
   --  input with std_dev > 0 is there. A bad std_dev or correlation matrix,
   --  or a core error, raises Binding_Error.
   package U is new Ricemath_Sky.Uncertain (Real);
   subtype Measured is U.Measured;
   subtype Propagated is U.Propagated;
   subtype Matrix is U.Matrix;

   function Phase_Angle
     (Elongation, Sun_Distance_Km, Moon_Distance_Km : Measured;
      Corr : Matrix := U.No_Corr) return Propagated;

   function Illuminated_Fraction
     (Phase_Angle : Measured; Corr : Matrix := U.No_Corr) return Propagated;

   function Bright_Limb_Angle
     (Sun_Right_Ascension, Sun_Declination,
      Moon_Right_Ascension, Moon_Declination : Measured;
      Corr : Matrix := U.No_Corr) return Propagated;

end Ricemath_Sky.Illumination;
