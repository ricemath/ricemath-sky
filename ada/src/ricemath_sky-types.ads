--  The public constants, structs and enums of the Rust crate, for one float
--  type. A constant that Rust builds from an f64 is built as Real (C64) from
--  a Long_Float constant.
generic
   type Real is digits <>;
package Ricemath_Sky.Types
  with SPARK_Mode => Off  --  float arithmetic in the constant expressions
is

   Pi_64 : constant Long_Float := 3.141592653589793;

   J2000_64                    : constant Long_Float := 2_451_545.0;
   Days_Per_Julian_Century_64  : constant Long_Float := 36_525.0;
   Seconds_Per_Day_64          : constant Long_Float := 86_400.0;
   Jd_Span_64                  : constant Long_Float := 365_250.0;
   Jd_Calendar_Min_64          : constant Long_Float := -1_930_999.5;
   Jd_Calendar_End_64          : constant Long_Float := 5_373_484.5;
   Earth_Equatorial_Radius_64  : constant Long_Float := 6_378.14;
   Earth_Flattening_64         : constant Long_Float := 1.0 / 298.257;
   Astronomical_Unit_Km_64     : constant Long_Float := 149_597_870.7;
   Sun_Rise_Set_Altitude_64    : constant Long_Float :=
     -50.0 / 60.0 * (Pi_64 / 180.0);

   J2000                   : constant Real := Real (J2000_64);
   Days_Per_Julian_Century : constant Real :=
     Real (Days_Per_Julian_Century_64);
   Seconds_Per_Day         : constant Real := Real (Seconds_Per_Day_64);
   Jd_Span                 : constant Real := Real (Jd_Span_64);
   Jd_Calendar_Min         : constant Real := Real (Jd_Calendar_Min_64);
   Jd_Calendar_End         : constant Real := Real (Jd_Calendar_End_64);
   Earth_Equatorial_Radius_Km : constant Real :=
     Real (Earth_Equatorial_Radius_64);
   Earth_Flattening        : constant Real := Real (Earth_Flattening_64);
   Astronomical_Unit_Km    : constant Real := Real (Astronomical_Unit_Km_64);
   Sun_Rise_Set_Altitude   : constant Real :=
     Real (Sun_Rise_Set_Altitude_64);

   --  A table of numbers for a batch call. Index 0 is the first element.
   type Real_Array is array (Natural range <>) of Real;

   type Equatorial is record
      Right_Ascension : Real;
      Declination     : Real;
   end record;

   type Horizontal is record
      Azimuth  : Real;
      Altitude : Real;
   end record;

   type Ecliptic is record
      Longitude : Real;
      Latitude  : Real;
   end record;

   type Hour_Angle_Declination is record
      Hour_Angle  : Real;
      Declination : Real;
   end record;

   type Nutation is record
      Longitude : Real;
      Obliquity : Real;
   end record;

   type Galactic is record
      Longitude : Real;
      Latitude  : Real;
   end record;

   type Moon_Position is record
      Longitude          : Real;
      Latitude           : Real;
      Distance           : Real;
      Parallax           : Real;
      Apparent_Longitude : Real;
      Right_Ascension    : Real;
      Declination        : Real;
   end record;

   type Observer_Position is record
      Rho_Sin : Real;
      Rho_Cos : Real;
   end record;

   type Moon_Illumination is record
      Elongation           : Real;
      Phase_Angle          : Real;
      Illuminated_Fraction : Real;
   end record;

   type Quarter is (New_Moon, First_Quarter, Full, Last_Quarter);

   type Moon_Quarter is record
      Phase : Quarter;
      Jd_Tt : Real;
   end record;

   type Moon_Apsis is record
      Perigee  : Boolean;
      Jd_Tt    : Real;
      Distance : Real;
   end record;

   type Moon_Node is record
      Ascending : Boolean;
      Jd_Tt     : Real;
   end record;

   type Lunar_Eclipse_Kind is (Penumbral, Partial, Total);

   type Lunar_Eclipse is record
      Kind                 : Lunar_Eclipse_Kind;
      Jd_Tt                : Real;
      Separation           : Real;
      Umbral_Magnitude     : Real;
      Penumbral_Magnitude  : Real;
   end record;

   type Solar_Eclipse_Kind is (Partial, Annular, Total);

   type Solar_Eclipse is record
      Kind          : Solar_Eclipse_Kind;
      Jd_Tt         : Real;
      Axis_Distance : Real;
   end record;

   type Body_State is record
      Right_Ascension   : Real;
      Declination       : Real;
      Standard_Altitude : Real;
   end record;

   --  A rise, transit or set time, when the event happens.
   type Optional_Time (Present : Boolean := False) is record
      case Present is
         when True =>
            Jd : Real;

         when False =>
            null;
      end case;
   end record;

   type Day_Events is record
      Rise    : Optional_Time;
      Transit : Optional_Time;
      The_Set : Optional_Time;
   end record;

   type Twilight is (Civil, Nautical, Astronomical);

   type Sun_Position is record
      True_Longitude     : Real;
      Apparent_Longitude : Real;
      Distance           : Real;
      Right_Ascension    : Real;
      Declination        : Real;
   end record;

   type Calendar_Date is record
      Year  : Integer;
      Month : Positive;
      Day   : Real;
   end record;

end Ricemath_Sky.Types;
