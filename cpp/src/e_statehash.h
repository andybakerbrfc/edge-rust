//----------------------------------------------------------------------------
//  EDGE Game State Checksum
//----------------------------------------------------------------------------

#ifndef __E_STATEHASH__
#define __E_STATEHASH__

// checksum of everything which matters to gameplay, for testing.
// Returns 0 when no level is being played.
unsigned long long E_GameStateHash(void);

#endif // __E_STATEHASH__

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
