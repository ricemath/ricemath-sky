# Batch methods

## mean_obliquity_batch

Definition: this is the table form of `mean_obliquity`. Each input slice must have the output
length. The function calls the scalar method for each row in order, without
changing its arithmetic. Invalid rows receive canonical NaN. The first scalar
error and its index are returned after every row is written. A length error
leaves the output untouched. Units, domain, and formula are the scalar method.

## greenwich_mean_sidereal_time_batch

Definition: this is the table form of `greenwich_mean_sidereal_time`. Each input slice must have the output
length. The function calls the scalar method for each row in order, without
changing its arithmetic. Invalid rows receive canonical NaN. The first scalar
error and its index are returned after every row is written. A length error
leaves the output untouched. Units, domain, and formula are the scalar method.

## illuminated_fraction_batch

Definition: this is the table form of `illuminated_fraction`. Each input slice must have the output
length. The function calls the scalar method for each row in order, without
changing its arithmetic. Invalid rows receive canonical NaN. The first scalar
error and its index are returned after every row is written. A length error
leaves the output untouched. Units, domain, and formula are the scalar method.

## tt_from_ut1_batch

Definition: this is the table form of `tt_from_ut1`. Each input slice must have the output
length. The function calls the scalar method for each row in order, without
changing its arithmetic. Invalid rows receive canonical NaN. The first scalar
error and its index are returned after every row is written. A length error
leaves the output untouched. Units, domain, and formula are the scalar method.

## ut1_from_tt_batch

Definition: this is the table form of `ut1_from_tt`. Each input slice must have the output
length. The function calls the scalar method for each row in order, without
changing its arithmetic. Invalid rows receive canonical NaN. The first scalar
error and its index are returned after every row is written. A length error
leaves the output untouched. Units, domain, and formula are the scalar method.

