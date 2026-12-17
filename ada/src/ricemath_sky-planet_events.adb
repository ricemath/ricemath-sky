with Ricemath_Sky.Frames;
with Ricemath_Sky.Math;
package body Ricemath_Sky.Planet_Events
  with SPARK_Mode => Off  --  float order of operations
is

   package M is new Ricemath_Sky.Math (Real);
   package F is new Ricemath_Sky.Frames (Real, Sky);

   --  A constant that Rust builds from an f64.
   function C (X : Long_Float) return Real is (Real (X));

   Pi        : constant Real := C (Sky.Pi_64);
   Half_Pi   : constant Real := C (Sky.Pi_64 / 2.0);
   Golden    : constant Real := C (0.618_033_988_749_894_9);
   Max_Step  : constant Real := C (10_000.0);
   Max_Days  : constant Real := C (30.0);
   Samples   : constant := 400;
   Max_Steps : constant := 100_000;
   Refine    : constant := 80;

   --  A failure inside a search; the fault is carried out by Failure.
   Failed : exception;

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   function Jd_Error (Name : String; Jd : Real) return Error is
   begin
      if Is_Finite (Jd) and then abs (Jd - Sky.J2000) <= Sky.Jd_Span then
         return (Kind => Ok);
      end if;
      return Invalid
        (Name, "must be finite and within 365250 days of J2000.0");
   end Jd_Error;

   function Positive_Error (Name : String; V : Real) return Error is
   begin
      if Is_Finite (V) and then V > 0.0 then
         return (Kind => Ok);
      end if;
      return Invalid (Name, "must be finite and above 0");
   end Positive_Error;

   function Next_Apsis_Kepler
     (Jd_Tt : Real; Kind : Apsis; Elements : Orbit)
      return Apsis_Results.Result
   is
      E : constant Real := Elements.Eccentricity;

      function Fail (Fault : Error) return Apsis_Results.Result is
        ((Ok => False, Fault => Fault));
   begin
      if Jd_Error ("jd_tt", Jd_Tt).Kind /= Ok then
         return Fail (Jd_Error ("jd_tt", Jd_Tt));
      elsif Jd_Error ("epoch_jd_tt", Elements.Epoch_Jd_Tt).Kind /= Ok then
         return Fail (Jd_Error ("epoch_jd_tt", Elements.Epoch_Jd_Tt));
      elsif not Is_Finite (Elements.Mean_Anomaly) then
         return Fail (Invalid ("mean_anomaly", "must be finite"));
      elsif Positive_Error ("mean_motion", Elements.Mean_Motion).Kind /= Ok
      then
         return Fail
           (Positive_Error ("mean_motion", Elements.Mean_Motion));
      elsif Positive_Error
        ("semi_major_axis", Elements.Semi_Major_Axis).Kind /= Ok
      then
         return Fail
           (Positive_Error ("semi_major_axis", Elements.Semi_Major_Axis));
      elsif not (Is_Finite (E) and then E >= 0.0 and then E < 1.0) then
         return Fail (Invalid ("eccentricity", "must be in [0, 1)"));
      end if;
      declare
         Target : constant Real := (if Kind = Perihelion then 0.0 else Pi);
         Factor : constant Real :=
           (if Kind = Perihelion then 1.0 - E else 1.0 + E);
         Now    : constant Real :=
           Elements.Mean_Anomaly
           + Elements.Mean_Motion * (Jd_Tt - Elements.Epoch_Jd_Tt);
         Time   : constant Real :=
           Jd_Tt
           + M.Wrap_Tau (Target - M.Wrap_Tau (Now)) / Elements.Mean_Motion;
      begin
         if Jd_Error ("jd_tt", Time).Kind /= Ok then
            return Fail (Jd_Error ("jd_tt", Time));
         end if;
         return
           (Ok    => True,
            Value => (Time, Elements.Semi_Major_Axis * Factor));
      end;
   end Next_Apsis_Kepler;

   --  The minimum of Fn in [Low, High] by golden-section search.
   function Golden_Min
     (Low, High : Real;
      Fn        : not null access function (T : Real) return Real)
      return Real
   is
      Lo : Real := Low;
      Hi : Real := High;
      X1 : Real := Hi - Golden * (Hi - Lo);
      X2 : Real := Lo + Golden * (Hi - Lo);
      F1 : Real := Fn (X1);
      F2 : Real := Fn (X2);
   begin
      for Step in 1 .. Refine loop
         if F1 < F2 then
            Hi := X2;
            X2 := X1;
            F2 := F1;
            X1 := Hi - Golden * (Hi - Lo);
            F1 := Fn (X1);
         else
            Lo := X1;
            X1 := X2;
            F1 := F2;
            X2 := Lo + Golden * (Hi - Lo);
            F2 := Fn (X2);
         end if;
      end loop;
      return (Lo + Hi) / 2.0;
   end Golden_Min;

   function Next_Apsis_Search
     (Jd_Tt       : Real;
      Kind        : Apsis;
      Step_Days   : Real;
      Distance_Au : not null access function (Jd_Tt : Real)
        return Distance_Results.Result)
      return Apsis_Results.Result
   is
      Sign    : constant Real := (if Kind = Perihelion then 1.0 else -1.0);
      Failure : Error;

      procedure Check (Fault : Error) is
      begin
         if Fault.Kind /= Ok then
            Failure := Fault;
            raise Failed;
         end if;
      end Check;

      --  The minimum of Signed is the wanted apsis.
      function Signed (T : Real) return Real is
      begin
         Check (Jd_Error ("jd_tt", T));
         declare
            D : constant Distance_Results.Result := Distance_Au (T);
         begin
            if not D.Ok then
               Check (D.Fault);
            elsif not Is_Finite (D.Value) then
               Check (No_Value_Error ("the distance is not finite"));
            end if;
            return Sign * D.Value;
         end;
      end Signed;
   begin
      Check (Jd_Error ("jd_tt", Jd_Tt));
      if not (Step_Days > 0.0 and then Step_Days <= Max_Step) then
         Check (Invalid ("step_days", "must be in (0, 10000]"));
      end if;
      declare
         T      : Real := Jd_Tt;
         Before : Real := Signed (T - Step_Days);
         Here   : Real := Signed (T);
         After  : Real;
      begin
         for Step in 1 .. Max_Steps loop
            After := Signed (T + Step_Days);
            if Here < Before and then Here <= After then
               declare
                  Time : constant Real :=
                    Golden_Min
                      (T - Step_Days, T + Step_Days, Signed'Access);
               begin
                  --  An extremum just before the start is not the answer.
                  if Time >= Jd_Tt then
                     return
                       (Ok    => True,
                        Value => (Time, Sign * Signed (Time)));
                  end if;
               end;
            end if;
            Before := Here;
            Here := After;
            T := T + Step_Days;
         end loop;
      end;
      return
        (Ok    => False,
         Fault => No_Convergence_Error ("no apsis within the step limit"));
   exception
      when Failed =>
         return (Ok => False, Fault => Failure);
   end Next_Apsis_Search;

   function Planet_Transit_Search
     (Query  : Transit_Query;
      Sun    : not null access function (Jd_Tt : Real)
        return Position_Results.Result;
      Planet : not null access function (Jd_Tt : Real)
        return Position_Results.Result)
      return Transit_Results.Result
   is
      Start  : constant Real := Query.Jd_Tt_Start;
      Finish : constant Real := Query.Jd_Tt_End;
      Failure : Error;

      --  Separation of the centres and the two semi-diameters at one time.
      type Discs is record
         Separation : Real;
         Sun        : Real;
         Planet     : Real;
         In_Front   : Boolean;
      end record;

      procedure Check (Fault : Error) is
      begin
         if Fault.Kind /= Ok then
            Failure := Fault;
            raise Failed;
         end if;
      end Check;

      procedure Check_Declination (Name : String; V : Real) is
      begin
         if not (Is_Finite (V) and then abs V <= Half_Pi) then
            Check (Invalid (Name, "must be finite and in [-pi/2, pi/2]"));
         end if;
      end Check_Declination;

      function Semi_Diameter (Radius_Km, Distance_Au : Real) return Real is
         Scale : constant Real := Distance_Au * Sky.Astronomical_Unit_Km;
         Ratio : constant Real :=
           (if Scale /= 0.0 then Radius_Km / Scale else 0.0);
      begin
         if not (Ratio > 0.0 and then Ratio < 1.0) then
            Check (No_Value_Error ("a distance is not valid"));
         end if;
         return M.Elementary.Arcsin (Ratio);
      end Semi_Diameter;

      function Place
        (Fn : not null access function (Jd_Tt : Real)
           return Position_Results.Result;
         T : Real) return Sky_Position
      is
         R : constant Position_Results.Result := Fn (T);
      begin
         if not R.Ok then
            Check (R.Fault);
         end if;
         return R.Value;
      end Place;

      function Discs_At (T : Real) return Discs is
         S : constant Sky_Position := Place (Sun, T);
         P : constant Sky_Position := Place (Planet, T);
      begin
         Check_Declination ("dec1", S.Declination);
         Check_Declination ("dec2", P.Declination);
         declare
            Separation : constant F.Real_Results.Result :=
              F.Angular_Separation
                (S.Right_Ascension, S.Declination,
                 P.Right_Ascension, P.Declination);
         begin
            if not Separation.Ok then
               Check (Separation.Fault);
            end if;
            return
              (Separation => Separation.Value,
               Sun        =>
                 Semi_Diameter (Query.Sun_Radius_Km, S.Distance),
               Planet     =>
                 Semi_Diameter (Query.Planet_Radius_Km, P.Distance),
               In_Front   => P.Distance < S.Distance);
         end;
      end Discs_At;

      function Separation_At (T : Real) return Real is
        (Discs_At (T).Separation);

      Step     : Real;
      Greatest : Real;

      function At_Sample (I : Natural) return Real is
        (Start + Step * Real (I));

      --  Inner is +1 for the exterior contacts and -1 for the interior ones.
      --  Steps from Greatest toward Limit until the discs are apart, then
      --  bisects.
      function Contact (Inner, Limit : Real) return Real is
         Toward : constant Real :=
           (if Limit > Greatest then Step else -Step);
         Inside : Real := Greatest;

         function Gap (T : Real) return Real is
            D : constant Discs := Discs_At (T);
         begin
            return D.Separation - (D.Sun + Inner * D.Planet);
         end Gap;
      begin
         for Count in 0 .. Samples loop
            declare
               Next    : Real := Inside + Toward;
               Outside : Real;
               Mid     : Real;
            begin
               if (Next - Limit) * Toward > 0.0 then
                  Next := Limit;
               end if;
               if Gap (Next) > 0.0 then
                  Outside := Next;
                  for Half in 1 .. Refine loop
                     Mid := (Inside + Outside) / 2.0;
                     if Gap (Mid) <= 0.0 then
                        Inside := Mid;
                     else
                        Outside := Mid;
                     end if;
                  end loop;
                  return (Inside + Outside) / 2.0;
               end if;
               Inside := Next;
            end;
         end loop;
         Check (No_Value_Error ("a contact is outside the window"));
         return Inside;
      end Contact;

      Best       : Natural := 0;
      Best_Value : Real := Real'Last;
      Found      : Transit;
   begin
      Check (Jd_Error ("jd_tt_start", Start));
      Check (Jd_Error ("jd_tt_end", Finish));
      if not (Finish > Start and then Finish - Start <= Max_Days) then
         Check
           (Invalid ("jd_tt_end", "must be 0 to 30 days after the start"));
      end if;
      Check (Positive_Error ("sun_radius_km", Query.Sun_Radius_Km));
      Check (Positive_Error ("planet_radius_km", Query.Planet_Radius_Km));

      Step := (Finish - Start) / Real (Samples);
      for I in 0 .. Samples loop
         declare
            Separation : constant Real := Separation_At (At_Sample (I));
         begin
            if Separation < Best_Value then
               Best := I;
               Best_Value := Separation;
            end if;
         end;
      end loop;
      if Best = 0 or else Best = Samples then
         return (Ok => True, Value => Found);
      end if;
      Greatest :=
        Golden_Min
          (At_Sample (Best - 1), At_Sample (Best + 1), Separation_At'Access);
      declare
         Middle : constant Discs := Discs_At (Greatest);
      begin
         if not Middle.In_Front
           or else Middle.Separation > Middle.Sun + Middle.Planet
         then
            return (Ok => True, Value => Found);
         end if;
         Found.Found := True;
         Found.Greatest := Greatest;
         Found.Min_Separation := Middle.Separation;
         Found.Exterior_Ingress := Contact (1.0, Start);
         Found.Exterior_Egress := Contact (1.0, Finish);
         if Middle.Separation < Middle.Sun - Middle.Planet then
            Found.Has_Interior := True;
            Found.Interior_Ingress := Contact (-1.0, Start);
            Found.Interior_Egress := Contact (-1.0, Finish);
         end if;
      end;
      return (Ok => True, Value => Found);
   exception
      when Failed =>
         return (Ok => False, Fault => Failure);
   end Planet_Transit_Search;

end Ricemath_Sky.Planet_Events;
