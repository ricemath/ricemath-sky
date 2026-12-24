--  Numbers with an uncertainty: the Measured type, the note and the result
--  record shared by the overloads of the in-scope functions. A plain call
--  does not use this package.
generic
   type Real is digits <>;
package Ricemath_Sky.Uncertain
  with SPARK_Mode => Off  --  float arithmetic
is

   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;

   type Note_Kind is (None, Near_Limit, Unavailable);

   subtype Text is String (1 .. 64);

   type Note is record
      Kind : Note_Kind := None;
      Len  : Natural := 0;
      Name : Text := [others => ' '];  --  input name or reason
   end record;

   type Gradient_Array is array (Positive range <>) of Real;

   --  The raw result; read the value with Value (it raises when the note
   --  is Unavailable).
   type Propagated (N : Positive) is record
      Raw      : Real;
      Std_Dev  : Real;
      Gradient : Gradient_Array (1 .. N);
      Note     : Uncertain.Note;
   end record;

   --  Raised by a bad std_dev, an error of the core, or a read of an
   --  unavailable value. The message names the reason.
   Binding_Error : exception;

   function Make_Note (Kind : Note_Kind; Text_In : String) return Note;

   --  "", "near_limit: <input>" or "unavailable: <reason>".
   function Image (N : Note) return String;

   function Value (P : Propagated) return Real;

   function Is_Valid_Std (S : Real) return Boolean is
     (S = S and then S >= 0.0 and then S <= Real'Last);

end Ricemath_Sky.Uncertain;
