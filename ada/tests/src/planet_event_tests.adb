with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Sky.Planet_Events;
with Ricemath_Sky.Types;

package body Planet_Event_Tests is

   use Ada.Numerics.Long_Elementary_Functions;
   use AUnit.Assertions;
   use type Ricemath_Sky.Error_Kind;

   package Sky is new Ricemath_Sky.Types (Long_Float);
   package Pe is new Ricemath_Sky.Planet_Events (Long_Float, Sky);
   use type Pe.Apsis;

   Pi     : constant Long_Float := Sky.Pi_64;
   Tau    : constant Long_Float := 2.0 * Pi;
   T0     : constant Long_Float := 2_451_600.25;
   Au_Km  : constant Long_Float := 149_597_870.7;
   Sun_Km : constant Long_Float := 700_000.0;
   Pl_Km  : constant Long_Float := 6_000.0;
   Rate   : constant Long_Float := 0.02;
   Mid    : constant Long_Float := 2_458_800.3;

   --  The orbit and the planet of the callbacks of the test in progress.
   Semi, Ecc, Period, Parallel, Range_Au : Long_Float := 1.0;

   --  X reduced to [0, Y).
   function Wrap (X, Y : Long_Float) return Long_Float is
     (X - Y * Long_Float'Floor (X / Y));

   --  The distance of the two-body orbit with perihelion at T0.
   function Radius (Jd : Long_Float) return Pe.Distance_Results.Result is
      Mean : constant Long_Float := Tau * Wrap ((Jd - T0) / Period, 1.0);
      X    : Long_Float := (if Ecc > 0.8 then Pi else Mean);
   begin
      for I in 1 .. 60 loop
         X := X - (X - Ecc * Sin (X) - Mean) / (1.0 - Ecc * Cos (X));
      end loop;
      return (Ok => True, Value => Semi * (1.0 - Ecc * Cos (X)));
   end Radius;

   function Flat (Jd : Long_Float) return Pe.Distance_Results.Result is
      pragma Unreferenced (Jd);
   begin
      return (Ok => True, Value => 1.0);
   end Flat;

   --  The Sun fixed on the equator at 1 au.
   function Sun (Jd : Long_Float) return Pe.Position_Results.Result is
      pragma Unreferenced (Jd);
   begin
      return (Ok => True, Value => (0.0, 0.0, 1.0));
   end Sun;

   --  A planet on the parallel, crossing right ascension 0 at Mid.
   function Planet (Jd : Long_Float) return Pe.Position_Results.Result is
   begin
      return
        (Ok    => True,
         Value => (Wrap (-Rate * (Jd - Mid), Tau), Parallel, Range_Au));
   end Planet;

   function Failing (Jd : Long_Float) return Pe.Position_Results.Result is
      pragma Unreferenced (Jd);
   begin
      return
        (Ok => False, Fault => Ricemath_Sky.No_Value_Error ("no place"));
   end Failing;

   Query : constant Pe.Transit_Query :=
     (Mid - 0.9, Mid + 1.1, Sun_Km, Pl_Km);

   procedure Near (Got, Want, Tolerance : Long_Float; What : String) is
   begin
      Assert (abs (Got - Want) <= Tolerance, What & Long_Float'Image (Got));
   end Near;

   procedure Test_Kepler (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Long_Float := 0.387;
      E : constant Long_Float := 0.2056;
      P : constant Long_Float := 87.969;
      O : constant Pe.Orbit := (T0, 0.0, Tau / P, A, E);

      procedure Check (Jd : Long_Float; K : Pe.Apsis; Want, R : Long_Float)
      is
         Got : constant Pe.Apsis_Results.Result :=
           Pe.Next_Apsis_Kepler (Jd, K, O);
      begin
         Assert (Got.Ok, "kepler ok");
         Near (Got.Value.Jd_Tt, Want, 1.0E-8, "kepler time");
         Near (Got.Value.Distance, R, 1.0E-15, "kepler distance");
      end Check;
   begin
      Check (T0 + 1.0, Pe.Perihelion, T0 + P, A * (1.0 - E));
      Check (T0 + 1.0, Pe.Aphelion, T0 + P / 2.0, A * (1.0 + E));
      Check (T0 - 10.0, Pe.Perihelion, T0, A * (1.0 - E));
   end Test_Kepler;

   --  Given the closed forms of the two-body apsis, when the Measured form
   --  runs, then the values have the bits of the plain call, the gradients
   --  and the std_dev follow the closed form (also with a correlation), and
   --  the seam and the near-limit notes are set.
   procedure Test_Kepler_Measured
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type Pe.F.U.Note_Kind;
      A : constant Long_Float := 0.387;
      E : constant Long_Float := 0.2056;
      P : constant Long_Float := 87.969;
      N : constant Long_Float := Tau / P;
      O : constant Pe.Orbit := (T0, 0.0, N, A, E);
      function Exact (V : Long_Float) return Pe.Measured is ((V, 0.0));
      function Elements (Ep, M0, Ec : Pe.Measured) return Pe.Orbit_Measured
      is ((Ep, M0, Exact (N), Exact (A), Ec));
      Plain : constant Pe.Apsis_Results.Result :=
        Pe.Next_Apsis_Kepler (T0 + 1.0, Pe.Perihelion, O);
      Sure : constant Pe.Apsis_Propagated :=
        Pe.Next_Apsis_Kepler
          (Exact (T0 + 1.0), Pe.Perihelion,
           Elements (Exact (T0), Exact (0.0), Exact (E)));
      Corr : constant Pe.Matrix (1 .. 6, 1 .. 6) :=
        [for I in 1 .. 6 => [for J in 1 .. 6 =>
           (if I = J then 1.0 elsif I + J = 5 then 0.5 else 0.0)]];
      S1   : constant Long_Float := 1.0E-3;
      S2   : constant Long_Float := 1.0E-4;
      Both : constant Pe.Apsis_Propagated :=
        Pe.Next_Apsis_Kepler
          (Exact (T0 + 1.0), Pe.Perihelion,
           Elements ((T0, S1), (0.0, S2), Exact (E)), Corr);
      Seam : constant Pe.Apsis_Propagated :=
        Pe.Next_Apsis_Kepler
          (((T0 + P - 1.0E-4), 1.0E-3), Pe.Perihelion,
           Elements (Exact (T0), Exact (0.0), Exact (E)));
      Edge : constant Pe.Apsis_Propagated :=
        Pe.Next_Apsis_Kepler
          (Exact (T0 + 1.0), Pe.Aphelion,
           Elements (Exact (T0), Exact (0.0), (0.99, 0.01)));
      Want : constant Long_Float :=
        Sqrt (S1 * S1 + S2 * S2 / (N * N) - 2.0 * 0.5 * S1 * S2 / N);
   begin
      Assert (Plain.Ok, "plain ok");
      Assert (Sure.Jd_Tt.Raw = Plain.Value.Jd_Tt, "time bits");
      Assert (Sure.Distance.Raw = Plain.Value.Distance, "distance bits");
      Assert (Sure.Jd_Tt.Std_Dev = 0.0 and then Sure.Distance.Std_Dev = 0.0,
              "exact inputs");
      Near (Sure.Jd_Tt.Gradient (3), -1.0 / N, 1.0E-12, "d time / d m0");
      Near (Sure.Distance.Gradient (5), 1.0 - E, 1.0E-15, "d r / d a");
      Near (Sure.Distance.Gradient (6), -A, 1.0E-15, "d r / d e");
      Near (Both.Jd_Tt.Std_Dev, Want, 1.0E-12, "correlated std_dev");
      Assert (Seam.Jd_Tt.Note.Kind = Pe.F.U.Unavailable, "seam unavailable");
      Assert (Edge.Distance.Note.Kind = Pe.F.U.Near_Limit,
              "near limit warning");
      Assert (Edge.Distance.Raw = A * (1.0 + 0.99), "near-limit bits");
   end Test_Kepler_Measured;

   procedure Test_Search (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);

      procedure Check (A, E, P, Step : Long_Float) is
      begin
         Semi := A;
         Ecc := E;
         Period := P;
         for K in Pe.Apsis loop
            declare
               Got  : constant Pe.Apsis_Results.Result :=
                 Pe.Next_Apsis_Search (T0 + 1.0, K, Step, Radius'Access);
               Want : constant Long_Float :=
                 T0 + (if K = Pe.Perihelion then P else P / 2.0);
               R    : constant Long_Float :=
                 A * (if K = Pe.Perihelion then 1.0 - E else 1.0 + E);
            begin
               Assert (Got.Ok, "search ok");
               Near (Got.Value.Jd_Tt, Want, 2.0E-7 * P + 1.0E-4, "time");
               Near (Got.Value.Distance, R, 1.0E-12 * A, "distance");
            end;
         end loop;
      end Check;
   begin
      Check (0.387, 0.2056, 87.969, 5.0);
      Check (1.0, 0.0167, 365.26, 10.0);
      Check (30.07, 0.009, 60_190.0, 500.0);
      Semi := 1.0;
      Ecc := 0.1;
      Period := 100.0;
      declare
         Got : constant Pe.Apsis_Results.Result :=
           Pe.Next_Apsis_Search
             (T0 - 0.001, Pe.Perihelion, 3.0, Radius'Access);
      begin
         Assert (Got.Ok, "apsis at the start");
         Near (Got.Value.Jd_Tt, T0, 1.0E-4, "apsis at the start");
      end;
   end Test_Search;

   procedure Test_Apsis_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Good : constant Pe.Orbit := (T0, 0.0, 0.1, 1.0, 0.1);

      procedure Named (O : Pe.Orbit; Name : String) is
         Got : constant Pe.Apsis_Results.Result :=
           Pe.Next_Apsis_Kepler (T0, Pe.Aphelion, O);
      begin
         Assert
           (not Got.Ok and then Got.Fault.Kind = Ricemath_Sky.Invalid_Input
            and then Ricemath_Sky.Image (Got.Fault.Name) = Name,
            Name);
      end Named;

      Zero_Step : constant Pe.Apsis_Results.Result :=
        Pe.Next_Apsis_Search (T0, Pe.Aphelion, 0.0, Flat'Access);
      No_Turn   : constant Pe.Apsis_Results.Result :=
        Pe.Next_Apsis_Search (T0, Pe.Aphelion, 1.0, Flat'Access);
   begin
      Named ((Good with delta Eccentricity => 1.0), "eccentricity");
      Named ((Good with delta Mean_Motion => 0.0), "mean_motion");
      Named ((Good with delta Semi_Major_Axis => -1.0), "semi_major_axis");
      Assert
        (not Zero_Step.Ok
         and then Zero_Step.Fault.Kind = Ricemath_Sky.Invalid_Input,
         "step_days");
      Assert
        (not No_Turn.Ok
         and then No_Turn.Fault.Kind = Ricemath_Sky.No_Convergence,
         "no apsis");
   end Test_Apsis_Errors;

   procedure Test_Transit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      B : constant Long_Float := 0.002;
      S : constant Long_Float := Arcsin (Sun_Km / Au_Km);
      P : constant Long_Float := Arcsin (Pl_Km / (0.7 * Au_Km));

      function Half (R : Long_Float) return Long_Float is
        (Arccos (Cos (R) / Cos (B)) / Rate);
   begin
      Parallel := B;
      Range_Au := 0.7;
      declare
         Got : constant Pe.Transit_Results.Result :=
           Pe.Planet_Transit_Search (Query, Sun'Access, Planet'Access);
         V   : Pe.Transit;
      begin
         Assert (Got.Ok and then Got.Value.Found, "transit");
         V := Got.Value;
         Assert (V.Has_Interior, "interior");
         Near (V.Greatest, Mid, 1.0E-4, "greatest");
         Near (V.Min_Separation, B, 1.0E-10, "separation");
         Near (V.Exterior_Ingress, Mid - Half (S + P), 1.0E-6, "c1");
         Near (V.Interior_Ingress, Mid - Half (S - P), 1.0E-6, "c2");
         Near (V.Interior_Egress, Mid + Half (S - P), 1.0E-6, "c3");
         Near (V.Exterior_Egress, Mid + Half (S + P), 1.0E-6, "c4");
      end;
   end Test_Transit;

   procedure Test_Transit_Edges
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);

      function Run (Q : Pe.Transit_Query) return Pe.Transit_Results.Result is
        (Pe.Planet_Transit_Search (Q, Sun'Access, Planet'Access));

      procedure Named (Q : Pe.Transit_Query; Name : String) is
         Got : constant Pe.Transit_Results.Result := Run (Q);
      begin
         Assert
           (not Got.Ok and then Got.Fault.Kind = Ricemath_Sky.Invalid_Input
            and then Ricemath_Sky.Image (Got.Fault.Name) = Name,
            Name);
      end Named;

      procedure Missed (B, Distance : Long_Float) is
      begin
         Parallel := B;
         Range_Au := Distance;
         declare
            Got : constant Pe.Transit_Results.Result := Run (Query);
         begin
            Assert (Got.Ok and then not Got.Value.Found, "no transit");
         end;
      end Missed;
   begin
      Missed (0.02, 0.7);
      Missed (0.0, 1.4);
      Parallel := Arcsin (Sun_Km / Au_Km);
      Range_Au := 0.7;
      declare
         Graze : constant Pe.Transit_Results.Result := Run (Query);
      begin
         Assert
           (Graze.Ok and then Graze.Value.Found
            and then not Graze.Value.Has_Interior,
            "grazing");
      end;
      Parallel := 0.0;
      Named ((Query with delta Jd_Tt_End => Query.Jd_Tt_Start), "jd_tt_end");
      Named ((Query with delta Sun_Radius_Km => 0.0), "sun_radius_km");
      Named
        ((Query with delta Planet_Radius_Km => -1.0), "planet_radius_km");
      declare
         Cut   : constant Pe.Transit_Results.Result :=
           Run ((Query with delta Jd_Tt_End => Mid + 0.05));
         Early : constant Pe.Transit_Results.Result :=
           Run ((Query with delta Jd_Tt_End => Mid - 0.5));
         Bad   : constant Pe.Transit_Results.Result :=
           Pe.Planet_Transit_Search (Query, Failing'Access, Planet'Access);
      begin
         Assert
           (not Cut.Ok and then Cut.Fault.Kind = Ricemath_Sky.No_Value,
            "cut window");
         Assert (Early.Ok and then not Early.Value.Found, "early window");
         Assert
           (not Bad.Ok and then Bad.Fault.Kind = Ricemath_Sky.No_Value,
            "callback error");
      end;
   end Test_Transit_Edges;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Kepler'Unrestricted_Access,
                        "two-body apsides");
      Register_Routine (T, Test_Kepler_Measured'Unrestricted_Access,
                        "two-body apsides with an uncertainty");
      Register_Routine (T, Test_Search'Unrestricted_Access,
                        "searched apsides");
      Register_Routine (T, Test_Apsis_Errors'Unrestricted_Access,
                        "apsis errors");
      Register_Routine (T, Test_Transit'Unrestricted_Access,
                        "transit contacts");
      Register_Routine (T, Test_Transit_Edges'Unrestricted_Access,
                        "transit misses, grazing and errors");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Planet events");
   end Name;

end Planet_Event_Tests;
