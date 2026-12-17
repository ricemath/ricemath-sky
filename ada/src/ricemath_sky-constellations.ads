--  Constellation lookup in boundary rows of the B1875.0 frame. Same checks
--  and same order as src/constellations.rs. No boundary table is built in.
with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Constellations
  with SPARK_Mode => Off  --  float comparisons
is

   package F is new Ricemath_Sky.Frames (Real, Sky);

   --  One row: the directions with Ra_Low <= right ascension < Ra_High and
   --  declination >= Dec_Low, radians. The label is returned as given.
   type Boundary is record
      Ra_Low       : Real;
      Ra_High      : Real;
      Dec_Low      : Real;
      Abbreviation : String (1 .. 3);
   end record;

   type Boundary_List is array (Positive range <>) of Boundary;

   --  Has_Match is False when no row holds the direction.
   type Match is record
      Has_Match    : Boolean;
      Abbreviation : String (1 .. 3);
   end record;

   package Match_Results is new F.Results (Match);

   --  TT Julian day of B1875.0, 2415020.31352 + (1875 - 1900) * 365.242198781.
   Jd_B1875 : constant Real :=
     Real (2_415_020.313_52 + (-25.0) * 365.242_198_781);

   --  Radians. Errors: right_ascension, declination, then boundaries (row
   --  ranges, non-increasing dec_low). No precession is applied.
   function Constellation_At_B1875
     (Right_Ascension, Declination : Real; Boundaries : Boundary_List)
      return Match_Results.Result;

   --  Precesses from the mean equinox of Jd_Tt to B1875.0 (IAU 1976), then
   --  looks up. Errors: right_ascension, declination, jd_tt, boundaries.
   function Constellation_At
     (Right_Ascension, Declination, Jd_Tt : Real; Boundaries : Boundary_List)
      return Match_Results.Result;

end Ricemath_Sky.Constellations;
