with Ada.Long_Float_Text_IO;
with Ricemath_Sky;
with Ricemath_Sky.Phases;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Sun_Events;
with Ricemath_Sky.Time;
with Ricemath_Sky.Types;

package body Sky_Example is

   package Sky is new Ricemath_Sky.Types (Long_Float);
   package Clock is new Ricemath_Sky.Time (Long_Float, Sky);
   package The_Sun is new Ricemath_Sky.Sun (Long_Float, Sky);
   package Phases is new Ricemath_Sky.Phases (Long_Float, Sky);
   package Events is new Ricemath_Sky.Sun_Events (Long_Float, Sky);

   LF : constant Character := Character'Val (10);

   function Fmt (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Fmt;

   function Line (Name : String; V : Long_Float) return String is
     (Name & " = " & Fmt (V) & LF);

   function Report return String is
      Delta_T  : constant Long_Float := 69.0;
      Latitude : constant Long_Float := 0.8988;   --  51.5 degrees north
      Lon      : constant Long_Float := -0.0017;  --  0.1 degrees west
      Day      : constant Clock.Real_Results.Result :=
        Clock.Julian_Day (2026, 12, 15.0);
      Jd       : constant Long_Float := Day.Value;
      Jd_Tt    : constant Clock.Real_Results.Result :=
        Clock.Tt_From_Ut1 (Jd, Delta_T);
      Pos      : constant The_Sun.Position_Results.Result :=
        The_Sun.Sun_Position (Jd_Tt.Value);
      Lit      : constant Phases.Illumination_Results.Result :=
        Phases.Moon_Illumination (Jd_Tt.Value);
      Rise     : constant Events.Rs.Events_Results.Result :=
        Events.Sun_Rise_Set (Jd, Delta_T, Latitude, Lon);
      Bad      : constant Clock.Real_Results.Result :=
        Clock.Julian_Day (2026, 13, 1.0);
   begin
      return Line ("julian_day", Jd)
        & Line ("sun right_ascension", Pos.Value.Right_Ascension)
        & Line ("sun declination", Pos.Value.Declination)
        & Line ("moon illuminated_fraction", Lit.Value.Illuminated_Fraction)
        & Line ("sunrise julian_day", Rise.Value.Rise.Jd)
        & "error: " & Ricemath_Sky.Error_Text (Bad.Fault) & LF;
   end Report;

end Sky_Example;
