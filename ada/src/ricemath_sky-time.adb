with Ricemath_Sky.Math;
package body Ricemath_Sky.Time
  with SPARK_Mode => Off  --  float order of operations
is

   --  A constant that Rust builds from an f64.
   function C (X : Long_Float) return Real is (Real (X));

   package M is new Ricemath_Sky.Math (Real);

   Unix_Epoch_Jd : constant Real := C (2_440_587.5);
   Delta_T_Limit : constant Real := C (1.0E6);

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   --  Floor division for a positive divisor.
   function Div_Euclid (X, Y : Integer) return Integer is
     (if X >= 0 then X / Y else -((-X + Y - 1) / Y));

   function Days_In_Month (Year, Month : Integer) return Integer is
   begin
      case Month is
         when 2 =>
            return
              (if Year mod 4 = 0
                 and then (Year mod 100 /= 0 or else Year mod 400 = 0)
               then 29 else 28);

         when 4 | 6 | 9 | 11 =>
            return 30;

         when others =>
            return 31;
      end case;
   end Days_In_Month;

   function Day_Number (Year, Month, Day : Integer) return Integer is
      A : constant Integer := Div_Euclid (14 - Month, 12);
      Y : constant Integer := Year + 4800 - A;
      M : constant Integer := Month + 12 * A - 3;
   begin
      return Day + Div_Euclid (153 * M + 2, 5) + 365 * Y
        + Div_Euclid (Y, 4) - Div_Euclid (Y, 100) + Div_Euclid (Y, 400)
        - 32_045;
   end Day_Number;

   --  The integer n with n <= x < n + 1, for x in [-2^29, 2^29), by
   --  bisection on the integers (no float-to-integer conversion).
   function Floor_To_Int (X : Real) return Integer is
      Lo : Integer := -(2 ** 29);
      Hi : Integer := 2 ** 29;
   begin
      while Hi - Lo > 1 loop
         declare
            Mid : constant Integer := Lo + (Hi - Lo) / 2;
         begin
            if Real (Mid) <= X then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return Lo;
   end Floor_To_Int;

   function Check_Finite (Name : String; V : Real) return Error is
     (if Is_Finite (V) then (Kind => Ok)
      else Invalid (Name, "must be finite"));

   function Check_Delta_T (V : Real) return Error is
     (if Is_Finite (V) and then abs V <= Delta_T_Limit then (Kind => Ok)
      else Invalid
        ("delta_t", "must be finite and at most 1e6 seconds in magnitude"));

   function Jd_In_Range (Jd : Real) return Boolean is
     (Is_Finite (Jd) and then Jd >= Sky.Jd_Calendar_Min
      and then Jd < Sky.Jd_Calendar_End);

   Range_Reason : constant String :=
     "must be finite and in the years -9999 ..= 9999";

   --  The first error of a year, month, day check, or Ok.
   function Date_Error (Year, Month : Integer; Day : Real) return Error is
   begin
      if Year < -9999 or else Year > 9999 then
         return Invalid ("year", "must be in -9999 ..= 9999");
      elsif Month < 1 or else Month > 12 then
         return Invalid ("month", "must be in 1 ..= 12");
      end if;
      declare
         Last : constant Real := Real (Days_In_Month (Year, Month));
      begin
         if not (Is_Finite (Day) and then Day >= 1.0
                 and then Day < Last + 1.0)
         then
            return Invalid
              ("day",
               "must be finite, at least 1 and below the days of the "
               & "month plus 1");
         end if;
      end;
      return (Kind => Ok);
   end Date_Error;

   function Julian_Day
     (Year : Integer; Month : Integer; Day : Real)
      return Real_Results.Result
   is
      E : constant Error := Date_Error (Year, Month, Day);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Whole    : constant Integer := Floor_To_Int (Day);
         Fraction : constant Real := Day - Real (Whole);
      begin
         return
           (Ok    => True,
            Value => (Real (Day_Number (Year, Month, Whole)) - 0.5)
                     + Fraction);
      end;
   end Julian_Day;

   function Calendar_Date (Jd : Real) return Date_Results.Result is
   begin
      if not Jd_In_Range (Jd) then
         return (Ok => False, Fault => Invalid ("jd", Range_Reason));
      end if;
      declare
         Shifted  : constant Real := Jd + 0.5;
         Z        : constant Integer := Floor_To_Int (Shifted);
         Fraction : constant Real := Shifted - Real (Z);
         A        : constant Integer := Z + 32_044;
         B        : constant Integer := Div_Euclid (4 * A + 3, 146_097);
         Cc       : constant Integer := A - Div_Euclid (146_097 * B, 4);
         D        : constant Integer := Div_Euclid (4 * Cc + 3, 1461);
         E        : constant Integer := Cc - Div_Euclid (1461 * D, 4);
         M        : constant Integer := Div_Euclid (5 * E + 2, 153);
         Day      : constant Integer :=
           E - Div_Euclid (153 * M + 2, 5) + 1;
         Month    : constant Integer := M + 3 - 12 * Div_Euclid (M, 10);
         Year     : constant Integer :=
           100 * B + D - 4800 + Div_Euclid (M, 10);
      begin
         return
           (Ok    => True,
            Value => (Year => Year, Month => Month,
                      Day  => Real (Day) + Fraction));
      end;
   end Calendar_Date;

   type Coefficients is array (Positive range <>) of Long_Float;

   --  Horner fold from the highest coefficient, as the Rust fold.
   function Horner (Cs : Coefficients; T : Real) return Real is
      Acc : Real := 0.0;
   begin
      for I in reverse Cs'Range loop
         Acc := Acc * T + C (Cs (I));
      end loop;
      return Acc;
   end Horner;

   function Delta_T (Year : Real) return Real_Results.Result is
   begin
      if not (Is_Finite (Year) and then Year >= -9999.0
              and then Year <= 9999.0)
      then
         return (Ok => False,
                 Fault => Invalid
                   ("year", "must be finite and in [-9999, 9999]"));
      end if;
      if Year >= 1900.0 and then Year < 1920.0 then
         return (True, Horner
           ([-2.79, 1.494_119, -0.059_893_9, 0.006_196_6, -0.000_197],
            Year - 1900.0));
      elsif Year >= 1920.0 and then Year < 1941.0 then
         return (True, Horner
           ([21.20, 0.844_93, -0.076_100, 0.002_093_6], Year - 1920.0));
      elsif Year >= 1941.0 and then Year < 1961.0 then
         return (True, Horner
           ([29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0], Year - 1950.0));
      elsif Year >= 1961.0 and then Year < 1986.0 then
         return (True, Horner
           ([45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0], Year - 1975.0));
      elsif Year >= 1986.0 and then Year < 2005.0 then
         return (True, Horner
           ([63.86, 0.3345, -0.060_374, 0.001_727_5, 0.000_651_814,
             0.000_023_735_99], Year - 2000.0));
      elsif Year >= 2005.0 and then Year < 2050.0 then
         return (True, Horner ([62.92, 0.322_17, 0.005_589], Year - 2000.0));
      end if;
      declare
         U        : constant Real := (Year - 1820.0) / 100.0;
         Parabola : constant Real := 32.0 * U * U - 20.0;
      begin
         if Year >= 2050.0 and then Year < 2150.0 then
            return (True, Parabola + C (0.5628) * (Year - 2150.0));
         end if;
         return (True, Parabola);
      end;
   end Delta_T;

   --  The arithmetic of the two calls, used by the plain and the batch call.
   function Tt_Value (Jd, Delta_T : Real) return Real is
     (Jd + Delta_T / Sky.Seconds_Per_Day);
   function Ut1_Value (Jd, Delta_T : Real) return Real is
     (Jd - Delta_T / Sky.Seconds_Per_Day);

   function Tt_From_Ut1 (Jd_Ut1, Delta_T : Real) return Real_Results.Result is
      E1 : constant Error := Check_Finite ("jd_ut1", Jd_Ut1);
      E2 : constant Error := Check_Delta_T (Delta_T);
   begin
      if E1.Kind /= Ok then
         return (Ok => False, Fault => E1);
      elsif E2.Kind /= Ok then
         return (Ok => False, Fault => E2);
      end if;
      return (True, Tt_Value (Jd_Ut1, Delta_T));
   end Tt_From_Ut1;

   function Ut1_From_Tt (Jd_Tt, Delta_T : Real) return Real_Results.Result is
      E1 : constant Error := Check_Finite ("jd_tt", Jd_Tt);
      E2 : constant Error := Check_Delta_T (Delta_T);
   begin
      if E1.Kind /= Ok then
         return (Ok => False, Fault => E1);
      elsif E2.Kind /= Ok then
         return (Ok => False, Fault => E2);
      end if;
      return (True, Ut1_Value (Jd_Tt, Delta_T));
   end Ut1_From_Tt;

   procedure Tt_From_Ut1_Batch
     (Jd_Ut1, Delta_T : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   is
      Off : constant Natural := Delta_T'First;
      Out_Off : constant Natural := Output'First;
   begin
      Bad_Index := -1;
      Fault := (Kind => Ok);
      for K in 0 .. Jd_Ut1'Length - 1 loop
         declare
            A : constant Real := Jd_Ut1 (Jd_Ut1'First + K);
            D : constant Real := Delta_T (Off + K);
            E : constant Error :=
              (if not Is_Finite (A) then Invalid ("jd_ut1", "must be finite")
               else Check_Delta_T (D));
         begin
            if E.Kind = Ok then
               Output (Out_Off + K) := Tt_Value (A, D);
            else
               Output (Out_Off + K) := M.Nan;
               if Bad_Index < 0 then
                  Bad_Index := K;
                  Fault := E;
               end if;
            end if;
         end;
      end loop;
   end Tt_From_Ut1_Batch;

   procedure Ut1_From_Tt_Batch
     (Jd_Tt, Delta_T : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   is
      Off : constant Natural := Delta_T'First;
      Out_Off : constant Natural := Output'First;
   begin
      Bad_Index := -1;
      Fault := (Kind => Ok);
      for K in 0 .. Jd_Tt'Length - 1 loop
         declare
            A : constant Real := Jd_Tt (Jd_Tt'First + K);
            D : constant Real := Delta_T (Off + K);
            E : constant Error :=
              (if not Is_Finite (A) then Invalid ("jd_tt", "must be finite")
               else Check_Delta_T (D));
         begin
            if E.Kind = Ok then
               Output (Out_Off + K) := Ut1_Value (A, D);
            else
               Output (Out_Off + K) := M.Nan;
               if Bad_Index < 0 then
                  Bad_Index := K;
                  Fault := E;
               end if;
            end if;
         end;
      end loop;
   end Ut1_From_Tt_Batch;

   function Day_Of_Week (Jd : Real) return Count_Results.Result is
      D : constant Date_Results.Result := Calendar_Date (Jd);
   begin
      if not D.Ok then
         return (Ok => False, Fault => D.Fault);
      end if;
      return (True, Floor_To_Int (Jd + 1.5) mod 7);
   end Day_Of_Week;

   function Day_Of_Year
     (Year : Integer; Month : Integer; Day : Integer)
      return Count_Results.Result
   is
      E     : constant Error := Date_Error (Year, Month, Real (Day));
      Total : Integer := Day;
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      for M in 1 .. 11 loop
         exit when M >= Month;
         Total := Total + Days_In_Month (Year, M);
      end loop;
      return (True, Total);
   end Day_Of_Year;

   function Gregorian_Easter (Year : Integer) return Month_Day_Results.Result
   is
   begin
      if Year < 1583 or else Year > 9999 then
         return (Ok => False,
                 Fault => Invalid ("year", "must be in 1583 ..= 9999"));
      end if;
      declare
         A  : constant Integer := Year mod 19;
         B  : constant Integer := Year / 100;
         Cc : constant Integer := Year mod 100;
         H  : constant Integer :=
           (19 * A + B - B / 4 - (B - (B + 8) / 25 + 1) / 3 + 15) mod 30;
         L  : constant Integer :=
           (32 + 2 * (B mod 4) + 2 * (Cc / 4) - H - Cc mod 4) mod 7;
         M  : constant Integer := (A + 11 * H + 22 * L) / 451;
         N  : constant Integer := H + L - 7 * M + 114;
      begin
         return (True, (Month => N / 31, Day => N mod 31 + 1));
      end;
   end Gregorian_Easter;

   function Jd_From_Unix (Seconds : Real) return Real_Results.Result is
      Start : constant Real :=
        (Sky.Jd_Calendar_Min - Unix_Epoch_Jd) * Sky.Seconds_Per_Day;
      Stop  : constant Real :=
        (Sky.Jd_Calendar_End - Unix_Epoch_Jd) * Sky.Seconds_Per_Day;
   begin
      if not (Is_Finite (Seconds) and then Seconds >= Start
              and then Seconds < Stop)
      then
         return (Ok => False, Fault => Invalid ("seconds", Range_Reason));
      end if;
      return (True, Unix_Epoch_Jd + Seconds / Sky.Seconds_Per_Day);
   end Jd_From_Unix;

   function Unix_From_Jd (Jd : Real) return Real_Results.Result is
      D : constant Date_Results.Result := Calendar_Date (Jd);
   begin
      if not D.Ok then
         return (Ok => False, Fault => D.Fault);
      end if;
      return (True, (Jd - Unix_Epoch_Jd) * Sky.Seconds_Per_Day);
   end Unix_From_Jd;

   --  Numbers with an uncertainty.

   Inf : constant Real := Real'Last;

   procedure Fail_On (Plain : Real_Results.Result) is
   begin
      if not Plain.Ok then
         raise U.Binding_Error with Error_Text (Plain.Fault);
      end if;
   end Fail_On;

   function One
     (Plain : Real_Results.Result; X, Lo, Hi, Slope : Real;
      Sd : Real; Name : String; Corr : Matrix) return Propagated
   is
   begin
      Fail_On (Plain);
      return U.Build
        (Raw => Plain.Value, Grad => [Slope], X => [X], Sd => [Sd],
         Lo => [Lo], Hi => [Hi], Names => [U.Name_Of (Name)], Corr => Corr);
   end One;

   function Two
     (Plain : Real_Results.Result; X1, X2, Lo2, Hi2, G1, G2, S1, S2 : Real;
      N1, N2 : String; Corr : Matrix) return Propagated
   is
   begin
      Fail_On (Plain);
      return U.Build
        (Raw => Plain.Value, Grad => [G1, G2], X => [X1, X2],
         Sd => [S1, S2], Lo => [-Inf, Lo2], Hi => [Inf, Hi2],
         Names => [U.Name_Of (N1), U.Name_Of (N2)], Corr => Corr);
   end Two;

   function Julian_Day
     (Year : Integer; Month : Integer; Day : Measured;
      Corr : Matrix := U.No_Corr) return Propagated
   is
      Last : constant Real :=
        (if Month in 1 .. 12 then Real (Days_In_Month (Year, Month))
         else 31.0);
   begin
      return One (Julian_Day (Year, Month, Day.Value), Day.Value, 1.0,
                  Last + 1.0, 1.0, Day.Std_Dev, "day", Corr);
   end Julian_Day;

   function Tt_From_Ut1
     (Jd_Ut1, Delta_T : Measured; Corr : Matrix := U.No_Corr)
      return Propagated is
     (Two (Tt_From_Ut1 (Jd_Ut1.Value, Delta_T.Value),
           Jd_Ut1.Value, Delta_T.Value, -Delta_T_Limit, Delta_T_Limit,
           1.0, 1.0 / Sky.Seconds_Per_Day, Jd_Ut1.Std_Dev, Delta_T.Std_Dev,
           "jd_ut1", "delta_t", Corr));

   function Ut1_From_Tt
     (Jd_Tt, Delta_T : Measured; Corr : Matrix := U.No_Corr)
      return Propagated is
     (Two (Ut1_From_Tt (Jd_Tt.Value, Delta_T.Value),
           Jd_Tt.Value, Delta_T.Value, -Delta_T_Limit, Delta_T_Limit,
           1.0, -1.0 / Sky.Seconds_Per_Day, Jd_Tt.Std_Dev, Delta_T.Std_Dev,
           "jd_tt", "delta_t", Corr));

   function Jd_From_Unix
     (Seconds : Measured; Corr : Matrix := U.No_Corr) return Propagated is
     (One (Jd_From_Unix (Seconds.Value), Seconds.Value,
           (Sky.Jd_Calendar_Min - Unix_Epoch_Jd) * Sky.Seconds_Per_Day,
           (Sky.Jd_Calendar_End - Unix_Epoch_Jd) * Sky.Seconds_Per_Day,
           1.0 / Sky.Seconds_Per_Day, Seconds.Std_Dev, "seconds", Corr));

   function Unix_From_Jd
     (Jd : Measured; Corr : Matrix := U.No_Corr) return Propagated is
     (One (Unix_From_Jd (Jd.Value), Jd.Value, Sky.Jd_Calendar_Min,
           Sky.Jd_Calendar_End, Sky.Seconds_Per_Day, Jd.Std_Dev, "jd", Corr));

   --  Value and slope of piece K of the delta T formula at Y (the piece is
   --  extended past its own years).
   procedure Delta_T_Piece (K : Natural; Y : Real; V, D : out Real) is
      procedure Poly (Origin : Long_Float; Co : Coefficients) is
         T  : constant Real := Y - C (Origin);
         Pw : Real := 1.0;
      begin
         V := Horner (Co, T);
         D := 0.0;
         for I in Co'First + 1 .. Co'Last loop
            D := D + Real (I - Co'First) * C (Co (I)) * Pw;
            Pw := Pw * T;
         end loop;
      end Poly;
   begin
      case K is
         when 1 =>
            Poly (1900.0, [-2.79, 1.494_119, -0.059_893_9, 0.006_196_6,
                           -0.000_197]);
         when 2 => Poly (1920.0, [21.20, 0.844_93, -0.076_100, 0.002_093_6]);
         when 3 => Poly (1950.0, [29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0]);
         when 4 => Poly (1975.0, [45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0]);
         when 5 => Poly (2000.0, [63.86, 0.3345, -0.060_374, 0.001_727_5,
                                  0.000_651_814, 0.000_023_735_99]);
         when 6 => Poly (2000.0, [62.92, 0.322_17, 0.005_589]);
         when others =>
            declare
               W : constant Real := (Y - 1820.0) / 100.0;
            begin
               V := 32.0 * W * W - 20.0;
               D := 64.0 * W / 100.0;
               if K = 7 then
                  V := V + C (0.5628) * (Y - 2150.0);
                  D := D + C (0.5628);
               end if;
            end;
      end case;
   end Delta_T_Piece;

   Edges : constant array (1 .. 8) of Real :=
     [1900.0, 1920.0, 1941.0, 1961.0, 1986.0, 2005.0, 2050.0, 2150.0];

   function Piece_At (V : Real) return Natural is
      N : Natural := 0;
   begin
      for E of Edges loop
         if V >= E then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Piece_At;

   function Delta_T
     (Year : Measured; Corr : Matrix := U.No_Corr) return Propagated
   is
      Plain : constant Real_Results.Result := Delta_T (Year.Value);
      Y     : constant Real := Year.Value;
      Sd    : constant Real := Year.Std_Dev;
      First, Last, Own : Natural;
      Best_K : Natural;
      Best_G, Step, V, D, V2, D2, G, S : Real;
      Slope : Real;
      Extra : U.Note;
   begin
      Fail_On (Plain);
      if not U.Is_Valid_Std (Sd) then
         raise U.Binding_Error with
           "std_dev of year must be finite and at least 0";
      end if;
      First := Piece_At (Y - 2.0 * Sd);
      Last  := Piece_At (Y + 2.0 * Sd);
      Own   := Piece_At (Y);
      Delta_T_Piece (Own, Y, V, D);
      Best_K := Own;
      Best_G := abs D * Sd;
      Step := 0.0;
      Slope := D;
      for K in First .. Last loop
         Delta_T_Piece (K, Y, V, G);
         if abs G * Sd > Best_G then
            Best_K := K;
            Best_G := abs G * Sd;
         end if;
         if K > First then
            declare
               Edge : constant Real := Edges (K);
            begin
               Delta_T_Piece (K, Edge, V, D2);
               Delta_T_Piece (K - 1, Edge, V2, D2);
               S := abs (V - V2);
               Step := Real'Max (Step, S);
            end;
         end if;
      end loop;
      if Sd > 0.0 and then Last > First then
         if Step > 0.01 * Best_G then
            raise U.Binding_Error with
              "unavailable: delta_t jumps within 2 standard deviations"
              & " of year";
         end if;
         Delta_T_Piece (Best_K, Y, V, G);
         declare
            Total : constant Real := Best_G + Step;
         begin
            Slope := (if Best_G > 0.0 then G * Total / Best_G else G);
         end;
         Extra := U.Make_Note (U.Near_Limit, "year");
      end if;
      return U.Build
        (Raw => Plain.Value, Grad => [Slope], X => [Y], Sd => [Sd],
         Lo => [-9999.0], Hi => [9999.0], Names => [U.Name_Of ("year")],
         Corr => Corr, Extra => Extra);
   end Delta_T;

end Ricemath_Sky.Time;
