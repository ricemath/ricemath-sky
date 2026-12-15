with Ricemath_Sky.Math;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Moon;
with Ricemath_Sky.Illumination;
package body Ricemath_Sky.Phases with SPARK_Mode => Off is  --  float math
   package Math is new Ricemath_Sky.Math (Real);
   package S is new Ricemath_Sky.Sun (Real, Sky);
   package M is new Ricemath_Sky.Moon (Real, Sky);
   package I is new Ricemath_Sky.Illumination (Real, Sky);
   Pi : constant Real := Real (Sky.Pi_64);
   Tau : constant Real := Real (2.0 * Sky.Pi_64);
   Half_Pi : constant Real := Real (Sky.Pi_64 / 2.0);
   Width : constant Real := Real (Long_Float'(1.0 / 1_073_741_824.0));
   function Moon_Illumination (Jd_Tt : Real)
      return Illumination_Results.Result
   is
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Solar : S.Position_Results.Result;
      Lunar : M.Position_Results.Result;
      Elongation : F.Real_Results.Result;
      Angle, Fraction : I.Result;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      Solar := S.Sun_Position (Jd_Tt);
      if not Solar.Ok then return (False, Solar.Fault); end if;
      Lunar := M.Moon_Position (Jd_Tt);
      if not Lunar.Ok then return (False, Lunar.Fault); end if;
      Elongation := F.Angular_Separation
        (Solar.Value.Apparent_Longitude, 0.0,
         Lunar.Value.Apparent_Longitude, Lunar.Value.Latitude);
      if not Elongation.Ok then return (False, Elongation.Fault); end if;
      Angle := I.Phase_Angle (Elongation.Value,
        Solar.Value.Distance * Sky.Astronomical_Unit_Km, Lunar.Value.Distance);
      if not Angle.Ok then return (False, Angle.Fault); end if;
      Fraction := I.Illuminated_Fraction (Angle.Value);
      if not Fraction.Ok then return (False, Fraction.Fault); end if;
      return (True, (Elongation.Value, Angle.Value, Fraction.Value));
   end Moon_Illumination;
   function Longitude_Difference (Jd : Real) return F.Real_Results.Result is
      Lunar : constant M.Position_Results.Result := M.Moon_Position (Jd);
      Solar : S.Position_Results.Result;
   begin
      if not Lunar.Ok then return (False, Lunar.Fault); end if;
      Solar := S.Sun_Position (Jd);
      if not Solar.Ok then return (False, Solar.Fault); end if;
      return (True, Math.Wrap_Tau
        (Lunar.Value.Apparent_Longitude - Solar.Value.Apparent_Longitude));
   end Longitude_Difference;
   function Residual (Jd, Target : Real) return F.Real_Results.Result is
      D : constant F.Real_Results.Result := Longitude_Difference (Jd);
      R : Real;
   begin
      if not D.Ok then return D; end if;
      R := Math.Wrap_Tau (D.Value - Target);
      return (True, (if R > Pi then R - Tau else R));
   end Residual;
   --  Shared sign-change bisection for phase searches. Coarse Real types
   --  stop when the bracket has no representable interior Julian day.
   function Bisect
     (Left, Right : Real; Rising : Boolean;
      Value : not null access function (Jd : Real)
        return F.Real_Results.Result)
      return F.Real_Results.Result
   is
      A : Real := Left;
      B : Real := Right;
      Mid : Real;
      G : F.Real_Results.Result;
   begin
      while B - A > Width loop
         Mid := (A + B) / 2.0;
         exit when Mid = A or else Mid = B;
         G := Value (Mid);
         if not G.Ok then return G; end if;
         if (G.Value < 0.0) = Rising then A := Mid;
         else B := Mid; end if;
      end loop;
      return (True, (A + B) / 2.0);
   end Bisect;
   function Next_Moon_Quarter (Jd_Tt : Real) return Quarter_Results.Result is
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Q, Ga, Gb, Root : F.Real_Results.Result;
      K : Positive := 1;
      Target, A, B : Real;
      function Value (Jd : Real) return F.Real_Results.Result is
        (Residual (Jd, Target));
   begin
      if E.Kind /= Ok then return (False, E); end if;
      Q := Longitude_Difference (Jd_Tt);
      if not Q.Ok then return (False, Q.Fault); end if;
      for J in 1 .. 3 loop
         if Q.Value >= Real (J) * Half_Pi then K := K + 1; end if;
      end loop;
      Target := Real (K) * Half_Pi;
      A := Jd_Tt;
      Ga := Value (A);
      if not Ga.Ok then return (False, Ga.Fault); end if;
      for J in 1 .. 10 loop
         B := A + 1.0;
         Gb := Value (B);
         if not Gb.Ok then return (False, Gb.Fault); end if;
         if Ga.Value < 0.0 and then Gb.Value >= 0.0 then
            Root := Bisect (A, B, True, Value'Access);
            if not Root.Ok then return (False, Root.Fault); end if;
            return (True, (Sky.Quarter'Val (K mod 4), Root.Value));
         end if;
         A := B;
         Ga := Gb;
      end loop;
      return (False, No_Convergence_Error
        ("no lunar quarter bracketed in ten days"));
   end Next_Moon_Quarter;
end Ricemath_Sky.Phases;
