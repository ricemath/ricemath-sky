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
   --  fraction=cos(i/2)**2. TT days to radians and fraction; distances in km.
   --  Check jd_tt first: finite and within J2000 +/-365250 days;
   --  position and geometry errors propagate in Rust order.
   function Moon_Illumination (Jd_Tt : Real)
      return Illumination_Results.Result;
   --  Next apparent longitude difference k*pi/2 strictly after TT Jd_Tt.
   --  Scan ten daily samples; bisect to 2**(-30) day or Real resolution.
   --  Returns phase and TT day. Invalid jd_tt includes sampled dates;
   --  position errors propagate; No_Convergence if no quarter is bracketed.
   function Next_Moon_Quarter (Jd_Tt : Real) return Quarter_Results.Result;

   type Local_Solar_Eclipse_Kind is (Partial, Annular, Total);
   --  TT Julian day; altitude of the Sun centre, radians, no refraction.
   type Local_Contact is record
      Jd_Tt, Sun_Altitude : Real;
   end record;
   --  Second_Contact and Third_Contact are valid only when Has_Inner.
   type Local_Circumstances is record
      Kind : Local_Solar_Eclipse_Kind;
      Maximum : Local_Contact;
      --  Fraction of the Sun diameter covered; Moon over Sun diameter.
      Magnitude, Moon_Sun_Ratio : Real;
      Has_Inner : Boolean;
      First_Contact, Second_Contact : Local_Contact;
      Third_Contact, Fourth_Contact : Local_Contact;
   end record;
   --  Has_Eclipse False: the disks do not overlap for this observer.
   type Local_Solar_Eclipse_Value (Has_Eclipse : Boolean := False) is record
      case Has_Eclipse is
         when True => Circumstances : Local_Circumstances;
         when False => null;
      end case;
   end record;
   package Local_Results is new F.Results (Local_Solar_Eclipse_Value);
   --  Contacts and magnitude for an observer, within Jd_Tt +/- 0.25 day.
   --  Delta_T = TT - UT1 seconds; geodetic latitude and east longitude in
   --  radians; height in metres. Errors in order: jd_tt, delta_t, latitude,
   --  longitude, height_m, then sampled times; No_Convergence if a contact
   --  is outside the search window. Accurate only for Real of f64 width.
   function Local_Solar_Eclipse
     (Jd_Tt, Delta_T, Latitude, Longitude, Height_M : Real)
      return Local_Results.Result;
end Ricemath_Sky.Phases;
