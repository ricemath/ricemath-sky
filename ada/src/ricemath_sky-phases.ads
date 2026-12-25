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

   --  Numbers with an uncertainty for Moon_Illumination: a Measured jd_tt
   --  and an optional correlation matrix. Three outputs, each with its own
   --  std_dev and gradient (central difference, one Richardson step, of the
   --  plain call); the value has the bits of the plain call. No seam.
   subtype Measured is F.Measured;
   subtype Propagated is F.Propagated;
   subtype Matrix is F.Matrix;

   type Illumination_Propagated is record
      Elongation           : Propagated (1);
      Phase_Angle          : Propagated (1);
      Illuminated_Fraction : Propagated (1);
   end record;

   function Moon_Illumination
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Illumination_Propagated;

   --  Numbers with an uncertainty for Next_Moon_Quarter: a Measured start
   --  day. The start day only selects the event, so the gradient and the
   --  std_dev are 0. Binding_Error "unavailable: ..." when the event that
   --  the search selects changes within 2 std_dev of the start day.
   type Quarter_Propagated is record
      Quarter : Sky.Quarter;
      Jd_Tt   : Propagated (1);
   end record;

   function Next_Moon_Quarter
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Quarter_Propagated;

   --  Umbra and penumbra radii of the Earth shadow at the Moon, radians;
   --  TT day. Errors: jd_tt, position errors in Rust order.
   type Shadow_Radii is record
      Umbra, Penumbra : Real;
   end record;
   package Shadow_Results is new F.Results (Shadow_Radii);
   function Lunar_Shadow_Radii (Jd_Tt : Real) return Shadow_Results.Result;

   --  Numbers with an uncertainty for Lunar_Shadow_Radii: a Measured jd_tt
   --  and an optional correlation matrix; two outputs (central difference,
   --  one Richardson step, of the plain call); the values have the bits of
   --  the plain call. No seam.
   type Shadow_Propagated is record
      Umbra, Penumbra : Propagated (1);
   end record;
   function Lunar_Shadow_Radii
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Shadow_Propagated;

   --  Next lunar perigee or apogee after TT Jd_Tt: 80 quarter-day scan steps
   --  of d(t+2**-7)-d(t-2**-7), bisection to 2**(-30) day. Distance in km.
   type Moon_Apsis is record
      Perigee : Boolean;
      Jd_Tt, Distance : Real;
   end record;
   package Apsis_Results is new F.Results (Moon_Apsis);
   function Next_Moon_Apsis (Jd_Tt : Real) return Apsis_Results.Result;

   --  Next lunar node after TT Jd_Tt: 16 one-day scan steps of the
   --  latitude, bisection to 2**(-30) day. Ascending: south to north.
   type Moon_Node is record
      Ascending : Boolean;
      Jd_Tt : Real;
   end record;
   package Node_Results is new F.Results (Moon_Node);
   function Next_Moon_Node (Jd_Tt : Real) return Node_Results.Result;

   --  Numbers with an uncertainty for the two searches above: a Measured
   --  start day. It only selects the event, so the gradient and the std_dev
   --  are 0. Binding_Error "unavailable: ..." when the selected event
   --  changes within 2 std_dev of the start day.
   type Apsis_Propagated is record
      Perigee : Boolean;
      Jd_Tt, Distance : Propagated (1);
   end record;
   type Node_Propagated is record
      Ascending : Boolean;
      Jd_Tt : Propagated (1);
   end record;
   function Next_Moon_Apsis
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Apsis_Propagated;
   function Next_Moon_Node
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Node_Propagated;

   --  Next lunar eclipse strictly after TT Jd_Tt among eight full Moons:
   --  the minimum of the antisolar separation within full Moon +/- 0.25 day
   --  (bisection to 2**(-30) day). Magnitudes use the lunar disk diameter.
   type Lunar_Eclipse_Kind is (Penumbral, Partial, Total);
   type Lunar_Eclipse is record
      Kind : Lunar_Eclipse_Kind;
      Jd_Tt, Separation, Umbral_Magnitude, Penumbral_Magnitude : Real;
   end record;
   package Lunar_Eclipse_Results is new F.Results (Lunar_Eclipse);
   function Next_Lunar_Eclipse (Jd_Tt : Real)
      return Lunar_Eclipse_Results.Result;

   --  Next solar eclipse strictly after TT Jd_Tt among eight new Moons:
   --  least distance of the shadow axis from the geocentre, in Earth
   --  equatorial radii.
   type Solar_Eclipse_Kind is (Partial, Annular, Total);
   type Solar_Eclipse is record
      Kind : Solar_Eclipse_Kind;
      Jd_Tt, Axis_Distance : Real;
   end record;
   package Solar_Eclipse_Results is new F.Results (Solar_Eclipse);
   function Next_Solar_Eclipse (Jd_Tt : Real)
      return Solar_Eclipse_Results.Result;

   --  Numbers with an uncertainty for the two eclipse searches: a Measured
   --  start day; it only selects the event, so gradient and std_dev are 0.
   --  Binding_Error "unavailable: ..." when the selected eclipse changes
   --  within 2 std_dev of the start day.
   type Lunar_Eclipse_Propagated is record
      Kind : Lunar_Eclipse_Kind;
      Jd_Tt, Separation, Umbral_Magnitude, Penumbral_Magnitude :
        Propagated (1);
   end record;
   type Solar_Eclipse_Propagated is record
      Kind : Solar_Eclipse_Kind;
      Jd_Tt, Axis_Distance : Propagated (1);
   end record;
   function Next_Lunar_Eclipse
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Lunar_Eclipse_Propagated;
   function Next_Solar_Eclipse
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Solar_Eclipse_Propagated;

   type Local_Solar_Eclipse_Kind is (Partial, Annular, Total);
   --  TT Julian day; altitude of the Sun centre, radians, no refraction.
   type Local_Contact is record
      Jd_Tt, Sun_Altitude : Real;
   end record;
   --  Has_Eclipse False: no overlap. Contacts 2 and 3 need Has_Inner.
   type Local_Solar_Eclipse_Value (Has_Eclipse : Boolean := False) is record
      case Has_Eclipse is
         when True =>
            Kind : Local_Solar_Eclipse_Kind;
            --  Fraction of the Sun diameter covered; Moon over Sun diameter.
            Magnitude, Moon_Sun_Ratio : Real;
            Has_Inner : Boolean;
            Maximum, First_Contact, Second_Contact : Local_Contact;
            Third_Contact, Fourth_Contact : Local_Contact;
         when False => null;
      end case;
   end record;
   package Local_Results is new F.Results (Local_Solar_Eclipse_Value);
   --  Within Jd_Tt +/- 0.25 day. Delta_T = TT - UT1 seconds; radians, east
   --  positive; metres. Errors: jd_tt, delta_t, latitude, longitude,
   --  height_m, sampled times, No_Convergence. Needs Real of f64 width.
   function Local_Solar_Eclipse
     (Jd_Tt, Delta_T, Latitude, Longitude, Height_M : Real)
      return Local_Results.Result;
end Ricemath_Sky.Phases;
