import React, {useState} from 'react'
import {createRoot} from 'react-dom/client'
import {approve, reconnect} from './client.js'

function View() {
  const [state, set] = useState({message: 'Offline'})
  async function confirm() {
    const message = await approve(state.current)
    set(previous => previous === state ? {message} : previous)
  }
  return <>
    <button onClick={async () => set(await reconnect())}>Reconnect</button>
    <button disabled={!state.current} onClick={confirm}>Approve</button>
    <output>{state.message}</output>
  </>
}
createRoot(document.body).render(<View/>)
