model: astra
kind: improve
write: vimlet/motion/objects.blood
on: vimlet-sentences
check: blood check && blood lint vimlet && blood test vimlet pkg/vimlet_host

# Make the new sentence motions easier to read

`vimlet/motion/objects.blood` already reads only the sentences around the cursor (improvement 30 in `IMPROVEMENTS.md`). Its answers are right. The check that couldn't pass was wrong and has been corrected. Now make the code as easy to read as the rest of the file, without changing any answer.

- **Move one sentence at a time.** `sentence_target` in the Rust (`rust/vimlet/src/motion/objects.rs`) repeats one step `count` times, and each step starts from the cursor that the last one returned. Do the same with the local search: one function for the next start, one for the previous. Then the case with `remaining % 2` isn't needed any more, because it comes out by itself. A count of 0 does what it does today.
- **Pick one way to say where a unit ends.** `limit` currently means the end of the text in some calls and the cursor in others. Remove it if one step at a time makes that possible. A motion backwards may read to the end of the sentence it starts in.
- **Keep the types where they were,** below the public function, so the diff stays small. If you think the new order is better, leave it for your reply.
- **Keep the comment** that explains why the starting point is safe, and make it as short as it can be.
- Prefer less code. Say in your reply what you removed.

Compare old and new on many random texts again before you finish, with a memory and time limit, and leave that program out of the project.
