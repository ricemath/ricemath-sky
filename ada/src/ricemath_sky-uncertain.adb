with Ada.Numerics.Generic_Elementary_Functions;
package body Ricemath_Sky.Uncertain
  with SPARK_Mode => Off  --  string handling
is

   package Elem is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Elementary_Sqrt (V : Real) return Real is (Elem.Sqrt (V));

   function Make_Note (Kind : Note_Kind; Text_In : String) return Note is
      N : Note;
      L : constant Natural := Natural'Min (Text_In'Length, Text'Length);
   begin
      N.Kind := Kind;
      N.Len := L;
      N.Name (1 .. L) := Text_In (Text_In'First .. Text_In'First + L - 1);
      return N;
   end Make_Note;

   function Image (N : Note) return String is
   begin
      case N.Kind is
         when None =>
            return "";
         when Near_Limit =>
            return "near_limit: " & N.Name (1 .. N.Len);
         when Unavailable =>
            return "unavailable: " & N.Name (1 .. N.Len);
      end case;
   end Image;

   function Name_Of (S : String) return Text is
      T : Text := [others => ' '];
      L : constant Natural := Natural'Min (S'Length, T'Length);
   begin
      T (1 .. L) := S (S'First .. S'First + L - 1);
      return T;
   end Name_Of;

   function Trim (T : Text) return String is
      L : Natural := T'Last;
   begin
      while L > 0 and then T (L) = ' ' loop
         L := L - 1;
      end loop;
      return T (1 .. L);
   end Trim;

   --  The check of the matrix shape and of the entries (diagonal, symmetry).
   procedure Check_Entries (N : Positive; C : Matrix) is
   begin
      for I in 1 .. N loop
         if not (C (I, I) = 1.0) then
            raise Binding_Error with
              "correlation matrix has a diagonal other than 1";
         end if;
         for J in 1 .. N loop
            if not (C (I, J) = C (J, I))
              or else abs C (I, J) > Real'Last
            then
               raise Binding_Error with
                 "correlation matrix is not symmetric";
            end if;
         end loop;
      end loop;
   end Check_Entries;

   --  One column J of the Cholesky factor, with a tolerance, as the Rust core.
   procedure Cholesky_Column
     (N : Positive; J : Positive; C : Matrix; L : in out Matrix)
   is
      S : Real := C (J, J);
      D : Real;
   begin
      for K in 1 .. J - 1 loop
         S := S - L (J, K) * L (J, K);
      end loop;
      if S < -1.0E-10 then
         raise Binding_Error with
           "correlation matrix is not positive semidefinite";
      end if;
      D := (if S > 0.0 then Elementary_Sqrt (S) else 0.0);
      L (J, J) := D;
      for I in J + 1 .. N loop
         declare
            T : Real := C (I, J);
         begin
            for K in 1 .. J - 1 loop
               T := T - L (I, K) * L (J, K);
            end loop;
            if D > 1.0E-12 then
               L (I, J) := T / D;
            elsif abs T > 1.0E-10 then
               raise Binding_Error with
                 "correlation matrix is not positive semidefinite";
            end if;
         end;
      end loop;
   end Cholesky_Column;

   procedure Check_Corr (N : Positive; Corr : Matrix) is
   begin
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         raise Binding_Error with "correlation matrix has the wrong size";
      end if;
      declare
         C : constant Matrix (1 .. N, 1 .. N) := Corr;
         L : Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
      begin
         Check_Entries (N, C);
         for J in 1 .. N loop
            Cholesky_Column (N, J, C, L);
         end loop;
      end;
   end Check_Corr;

   --  The quadratic form of the gradient with the covariance.
   function Variance
     (N        : Positive;
      Grad, Sd : Gradient_Array;
      Corr     : Matrix;
      Has_Corr : Boolean) return Real
   is
      V : Real := 0.0;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Rij : constant Real :=
                 (if not Has_Corr then (if I = J then 1.0 else 0.0)
                  else Corr (Corr'First (1) + I - 1, Corr'First (2) + J - 1));
            begin
               if Rij /= 0.0 then
                  V := V
                    + Grad (Grad'First + I - 1) * Sd (Sd'First + I - 1)
                    * Rij
                    * Grad (Grad'First + J - 1) * Sd (Sd'First + J - 1);
               end if;
            end;
         end loop;
      end loop;
      return V;
   end Variance;

   --  The note for the first input within two Sd of a limit, if any.
   function Limit_Note
     (N : Positive; X, Sd, Lo, Hi : Gradient_Array; Names : Name_Array;
      Old : Note) return Note
   is
   begin
      for I in 1 .. N loop
         declare
            Xi : constant Real := X (X'First + I - 1);
            Si : constant Real := Sd (Sd'First + I - 1);
         begin
            if Si > 0.0
              and then (Xi - 2.0 * Si < Lo (Lo'First + I - 1)
                        or else Xi + 2.0 * Si > Hi (Hi'First + I - 1))
            then
               return Make_Note
                 (Near_Limit, Trim (Names (Names'First + I - 1)));
            end if;
         end;
      end loop;
      return Old;
   end Limit_Note;

   function Build
     (Raw   : Real;
      Grad  : Gradient_Array;
      X, Sd : Gradient_Array;
      Lo    : Gradient_Array;
      Hi    : Gradient_Array;
      Names : Name_Array;
      Corr  : Matrix := No_Corr;
      Extra : Note := (Kind => None, Len => 0, Name => [others => ' ']))
      return Propagated
   is
      N : constant Positive := Grad'Length;
      R : Propagated (N) :=
        (N => N, Raw => Raw, Std_Dev => 0.0, Gradient => Grad,
         Note => Extra);
      Has_Corr : constant Boolean := Corr'Length (1) > 0;
   begin
      for I in 1 .. N loop
         if not Is_Valid_Std (Sd (Sd'First + I - 1)) then
            raise Binding_Error with
              "std_dev of " & Trim (Names (Names'First + I - 1))
              & " must be finite and at least 0";
         end if;
      end loop;
      if Has_Corr then
         Check_Corr (N, Corr);
      end if;
      R.Std_Dev :=
        Elementary_Sqrt (Real'Max (Variance (N, Grad, Sd, Corr, Has_Corr), 0.0));
      if R.Note.Kind = None then
         R.Note := Limit_Note (N, X, Sd, Lo, Hi, Names, R.Note);
      end if;
      return R;
   end Build;

   function Value (P : Propagated) return Real is
   begin
      if P.Note.Kind = Unavailable then
         raise Binding_Error with Image (P.Note);
      end if;
      return P.Raw;
   end Value;

   function Num_Propagate
     (Eval  : not null access function (X : Gradient_Array)
                                        return Gradient_Array;
      Index : Positive;
      Raw   : Real;
      X, Sd : Gradient_Array;
      Step  : Gradient_Array;
      Wrap  : Real;
      Lo    : Gradient_Array;
      Hi    : Gradient_Array;
      Names : Name_Array;
      Corr  : Matrix := No_Corr) return Propagated
   is
      N : constant Positive := X'Length;
      G : Gradient_Array (1 .. N) := [others => 0.0];

      --  A difference between the points Xa and Xb of input I.
      function Slope (I : Positive; Ha, Hb : Real) return Real is
         Xa : Gradient_Array := X;
         Xb : Gradient_Array := X;
         Pt : constant Positive := X'First + I - 1;
      begin
         Xa (Pt) := X (Pt) + Ha;
         Xb (Pt) := X (Pt) + Hb;
         declare
            Dx : constant Real := Xa (Pt) - Xb (Pt);
            D  : Real := Eval (Xa) (Index) - Eval (Xb) (Index);
         begin
            if Wrap > 0.0 then
               D := D - Wrap * Real'Rounding (D / Wrap);
            end if;
            return D / Dx;
         end;
      end Slope;

      --  Central difference; at the edge of the range of the plain call
      --  (the perturbed call raises) a one-sided difference.
      function Diff (I : Positive; H : Real) return Real is
      begin
         return Slope (I, H, -H);
      exception
         when Binding_Error =>
            begin
               return Slope (I, 0.0, -H);
            exception
               when Binding_Error => return Slope (I, H, 0.0);
            end;
      end Diff;
   begin
      for I in 1 .. N loop
         begin
            declare
               H : constant Real :=
                 Real'Max (Step (Step'First + I - 1),
                           8.0 * abs X (X'First + I - 1) * Real'Epsilon);
               D1 : constant Real := Diff (I, H);
               D2 : constant Real := Diff (I, H / 2.0);
            begin
               G (I) := (4.0 * D2 - D1) / 3.0;
            end;
         end;
      end loop;
      return Build (Raw, G, X, Sd, Lo, Hi, Names, Corr);
   end Num_Propagate;

end Ricemath_Sky.Uncertain;
