with Ricemath_Sky.Math;
package body Ricemath_Sky.Illumination
  with SPARK_Mode => Off  --  float order of operations
is

   package M is new Ricemath_Sky.Math (Real);

   function C (X : Long_Float) return Real is (Real (X));

   Pi      : constant Real := C (Sky.Pi_64);
   Half_Pi : constant Real := C (Sky.Pi_64 / 2.0);

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   function Fail (Name, Reason : String) return Result is
     (Ok => False, Fault => Invalid (Name, Reason));

   function Zero_Pi_Bad (V : Real) return Boolean is
     (not (Is_Finite (V) and then V >= 0.0 and then V <= Pi));

   function Distance_Bad (V : Real) return Boolean is
     (not (Is_Finite (V) and then V > 0.0));

   function Latitude_Bad (V : Real) return Boolean is
     (not (Is_Finite (V) and then V >= -Half_Pi and then V <= Half_Pi));

   function Phase_Angle
     (Elongation, Sun_Distance_Km, Moon_Distance_Km : Real) return Result
   is
   begin
      if Zero_Pi_Bad (Elongation) then
         return Fail ("elongation", "must be finite and in [0, pi]");
      elsif Distance_Bad (Sun_Distance_Km) then
         return Fail ("sun_distance_km", "must be finite and greater than 0");
      elsif Distance_Bad (Moon_Distance_Km) then
         return Fail
           ("moon_distance_km", "must be finite and greater than 0");
      end if;
      declare
         S      : constant Real := M.Elementary.Sin (Elongation);
         Cs     : constant Real := M.Elementary.Cos (Elongation);
         Scale  : constant Real :=
           (if Sun_Distance_Km > Moon_Distance_Km then Sun_Distance_Km
            else Moon_Distance_Km);
         Scaled : constant Boolean :=
           Scale > C (1.0E100) or else Scale < C (1.0E-100);
         Sun    : constant Real :=
           (if Scaled then Sun_Distance_Km / Scale else Sun_Distance_Km);
         Moon   : constant Real :=
           (if Scaled then Moon_Distance_Km / Scale else Moon_Distance_Km);
      begin
         return (Ok => True, Value => M.Atan2 (Sun * S, Moon - Sun * Cs));
      end;
   end Phase_Angle;

   function Illuminated_Fraction (Phase_Angle : Real) return Result is
   begin
      if Zero_Pi_Bad (Phase_Angle) then
         return Fail ("phase_angle", "must be finite and in [0, pi]");
      end if;
      declare
         Half : constant Real := M.Elementary.Cos (Phase_Angle / 2.0);
      begin
         return (Ok => True, Value => Half * Half);
      end;
   end Illuminated_Fraction;

   function Bright_Limb_Angle
     (Sun_Right_Ascension, Sun_Declination,
      Moon_Right_Ascension, Moon_Declination : Real) return Result
   is
   begin
      if not Is_Finite (Sun_Right_Ascension) then
         return Fail ("sun_right_ascension", "must be finite");
      elsif Latitude_Bad (Sun_Declination) then
         return Fail
           ("sun_declination", "must be finite and in [-pi/2, pi/2]");
      elsif not Is_Finite (Moon_Right_Ascension) then
         return Fail ("moon_right_ascension", "must be finite");
      elsif Latitude_Bad (Moon_Declination) then
         return Fail
           ("moon_declination", "must be finite and in [-pi/2, pi/2]");
      end if;
      declare
         Da : constant Real := Sun_Right_Ascension - Moon_Right_Ascension;
         S0 : constant Real := M.Elementary.Sin (Sun_Declination);
         C0 : constant Real := M.Elementary.Cos (Sun_Declination);
         S  : constant Real := M.Elementary.Sin (Moon_Declination);
         Cm : constant Real := M.Elementary.Cos (Moon_Declination);
         Sa : constant Real := M.Elementary.Sin (Da);
         Ca : constant Real := M.Elementary.Cos (Da);
      begin
         return
           (Ok    => True,
            Value => M.Wrap_Tau (M.Atan2 (C0 * Sa, S0 * Cm - C0 * S * Ca)));
      end;
   end Bright_Limb_Angle;

end Ricemath_Sky.Illumination;
