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

   type Name_Array is array (Positive range <>) of Text;

   --  A correlation matrix of N inputs; No_Corr (an empty matrix) means the
   --  identity.
   type Matrix is array (Positive range <>, Positive range <>) of Real;
   No_Corr : constant Matrix (1 .. 0, 1 .. 0) := [others => [others => 0.0]];

   --  Raised by a bad std_dev, an error of the core, or a read of an
   --  unavailable value. The message names the reason.
   Binding_Error : exception;

   function Make_Note (Kind : Note_Kind; Text_In : String) return Note;

   --  "", "near_limit: <input>" or "unavailable: <reason>".
   function Image (N : Note) return String;

   --  The name as an array element (blank padded).
   function Name_Of (S : String) return Text;

   --  Checks the std_devs and the correlation matrix (diagonal 1, symmetric,
   --  positive semidefinite), raises Binding_Error when bad. Builds the
   --  result: the raw value, the gradient, the std_dev from the full
   --  gradient and the correlation matrix (identity when Corr is
   --  No_Corr), and the near_limit note for the first input whose
   --  value +- 2 std_dev leaves [Lo, Hi]. A given Note of Kind /= None
   --  replaces the range note.
   function Build
     (Raw   : Real;
      Grad  : Gradient_Array;
      X, Sd : Gradient_Array;
      Lo    : Gradient_Array;
      Hi    : Gradient_Array;
      Names : Name_Array;
      Corr  : Matrix := No_Corr;
      Extra : Note := (Kind => None, Len => 0, Name => [others => ' ']))
      return Propagated;

   --  Builds one output of a function with no closed gradient here: the
   --  gradient is a central difference with one Richardson step (error of
   --  order step**4) of Eval, which returns all outputs of the plain call
   --  for the inputs X and raises Binding_Error for a core error. Step is
   --  the base step of each input, widened to 8 ulp of the value. Wrap
   --  (above 0) is the period of an angle output: a jump of a whole turn
   --  in a difference is removed. Raw is the plain value, never recomputed.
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
      Corr  : Matrix := No_Corr) return Propagated;

   function Value (P : Propagated) return Real;

   function Is_Valid_Std (S : Real) return Boolean is
     (S = S and then S >= 0.0 and then S <= Real'Last);

end Ricemath_Sky.Uncertain;
